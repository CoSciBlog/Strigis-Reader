use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tauri::Manager;

type Result<T> = std::result::Result<T, &'static str>;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Speech {
    voice: String,
    text: String,
    pitch: f64,
    rate: f64,
}

impl Speech {
    fn valid(&self) -> bool {
        !self.text.trim().is_empty()
            && self.text.len() <= 4096
            && self.voice.len() <= 1024
            && (0.5..=2.0).contains(&self.pitch)
            && (0.5..=2.0).contains(&self.rate)
    }
}

#[tauri::command]
pub fn reader_event(speech: bool) {
    crate::log(
        "warn",
        if speech {
            "reader.speech_failed"
        } else {
            "reader.control_failed"
        },
    );
}

#[cfg(windows)]
mod desktop {
    use super::*;
    use windows::{
        Media::SpeechSynthesis::SpeechSynthesizer,
        Storage::Streams::{Buffer, DataReader, InputStreamOptions},
        System::Display::DisplayRequest,
        Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS},
        core::{HSTRING, Result as WinResult},
    };

    thread_local! {
        static DISPLAY:std::cell::RefCell<Option<DisplayRequest>>=const{std::cell::RefCell::new(None)};
    }

    #[derive(Default)]
    pub struct Desktop {
        fullscreen: std::sync::Mutex<Option<bool>>,
    }
    impl Desktop {
        pub fn apply(
            &self,
            window: &tauri::WebviewWindow,
            active: bool,
            full: bool,
            awake: bool,
        ) -> Result<Value> {
            let mut original = self.fullscreen.lock().map_err(|_| "device")?;
            // Fullscreen may belong to the shell even without a reader session.
            if (active || full) && original.is_none() {
                *original = Some(window.is_fullscreen().map_err(|_| "device")?);
            }
            if let Some(was) = *original {
                let desired = was || full;
                if window.is_fullscreen().map_err(|_| "device")? != desired {
                    window.set_fullscreen(desired).map_err(|_| "device")?;
                }
                if !active && !full {
                    *original = None
                }
            }
            // DisplayRequest must be created and released on the same thread.
            let (send, recv) = std::sync::mpsc::channel();
            window
                .run_on_main_thread(move || {
                    let result = DISPLAY.with(|state| -> Result<Value> {
                        let mut stored = state.borrow_mut();
                        if active && awake {
                            if stored.is_none() {
                                let request = DisplayRequest::new().map_err(|_| "device")?;
                                request.RequestActive().map_err(|_| "device")?;
                                *stored = Some(request);
                            }
                        } else if let Some(request) = stored.as_ref() {
                            request.RequestRelease().map_err(|_| "device")?;
                            *stored = None;
                        }
                        let mut power = SYSTEM_POWER_STATUS::default();
                        // SAFETY: the OS writes one initialized structure for the duration of this call.
                        if unsafe { GetSystemPowerStatus(&mut power) }.is_ok()
                            && power.BatteryFlag & 128 == 0
                            && power.BatteryLifePercent <= 100
                        {
                            return Ok(json!({"battery":power.BatteryLifePercent}));
                        }
                        Ok(json!({}))
                    });
                    let _ = send.send(result);
                })
                .map_err(|_| "device")?;
            recv.recv().map_err(|_| "device")?
        }
    }

    pub fn voices() -> WinResult<Value> {
        let mut list = Vec::new();
        for voice in SpeechSynthesizer::AllVoices()? {
            list.push(json!({"id":voice.Id()?.to_string(),"name":voice.DisplayName()?.to_string(),"language":voice.Language()?.to_string()}));
        }
        Ok(Value::Array(list))
    }

    pub fn synthesize(args: Speech) -> WinResult<Vec<u8>> {
        let voice = SpeechSynthesizer::AllVoices()?
            .into_iter()
            .find(|v| v.Id().is_ok_and(|id| id == args.voice.as_str()))
            .ok_or_else(windows::core::Error::empty)?;
        let synth = SpeechSynthesizer::new()?;
        synth.SetVoice(&voice)?;
        synth.Options()?.SetAudioPitch(args.pitch)?;
        synth.Options()?.SetSpeakingRate(args.rate)?;
        let stream = synth
            .SynthesizeTextToStreamAsync(&HSTRING::from(args.text))?
            .join()?;
        let size = stream.Size()?;
        if size == 0 || size > 16 * 1024 * 1024 {
            return Err(windows::core::Error::empty());
        }
        let n = size as u32;
        let buffer = stream
            .ReadAsync(&Buffer::Create(n)?, n, InputStreamOptions::None)?
            .join()?;
        let mut data = vec![0u8; n as usize];
        DataReader::FromBuffer(&buffer)?.ReadBytes(&mut data)?;
        Ok(data)
    }

    #[test]
    fn installed_voice_can_generate_local_audio() {
        let list = voices().unwrap();
        let Some(id) = list[0]["id"].as_str() else {
            eprintln!("No local Windows voice installed. Skipping audio assertion.");
            return;
        };
        let data = synthesize(Speech {
            voice: id.into(),
            text: "A small island.".into(),
            rate: 1.0,
            pitch: 1.0,
        })
        .unwrap();
        assert!(data.starts_with(b"RIFF") && data.len() > 44);
        eprintln!("Local Windows voice generated waveform audio");
    }
}
#[cfg(windows)]
pub use desktop::Desktop;
#[cfg(target_os = "android")]
pub struct Android(pub tauri::plugin::PluginHandle<tauri::Wry>);

#[tauri::command]
pub async fn reader_voices(app: tauri::AppHandle) -> Result<Value> {
    #[cfg(windows)]
    {
        drop(app);
        tauri::async_runtime::spawn_blocking(desktop::voices)
            .await
            .map_err(|_| "speech")?
            .map_err(|_| "speech")
    }
    #[cfg(target_os = "android")]
    app.state::<Android>()
        .0
        .run_mobile_plugin_async("voices", json!({}))
        .await
        .map_err(|_| "speech")
}

#[tauri::command]
pub async fn reader_speak(
    app: tauri::AppHandle,
    token: String,
    args: Speech,
) -> Result<tauri::ipc::Response> {
    if !args.valid() || !app.state::<crate::reader::Reader>().owns(&token) {
        return Err("speech");
    }
    #[cfg(windows)]
    let bytes = tauri::async_runtime::spawn_blocking(move || desktop::synthesize(args))
        .await
        .map_err(|_| "speech")?
        .map_err(|_| "speech")?;
    #[cfg(target_os = "android")]
    let bytes = {
        app.state::<Android>()
            .0
            .run_mobile_plugin_async::<Value>("speak", args)
            .await
            .map_err(|_| "speech")?;
        Vec::<u8>::new()
    };
    Ok(tauri::ipc::Response::new(bytes))
}

#[tauri::command]
pub async fn reader_silence(app: tauri::AppHandle) -> Result<()> {
    #[cfg(target_os = "android")]
    app.state::<Android>()
        .0
        .run_mobile_plugin_async::<Value>("silence", json!({}))
        .await
        .map_err(|_| "speech")?;
    #[cfg(windows)]
    drop(app);
    Ok(())
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Screen {
    full: bool,
    #[serde(default, rename = "menuInsets")]
    menu_insets: bool,
    awake: bool,
    orientation: String,
    volume: bool,
}

#[tauri::command]
pub async fn reader_device(
    window: tauri::WebviewWindow,
    token: Option<String>,
    options: Screen,
) -> Result<Value> {
    let active = token.is_some();
    if let Some(id) = token
        && !window.state::<crate::reader::Reader>().owns(&id)
    {
        return Err("device");
    }
    #[cfg(windows)]
    return window
        .state::<Desktop>()
        .apply(&window, active, options.full, options.awake);
    #[cfg(target_os = "android")]
    window
        .state::<Android>()
        .0
        .run_mobile_plugin_async("screen", json!({"active":active,"options":options}))
        .await
        .map_err(|_| "device")
}
