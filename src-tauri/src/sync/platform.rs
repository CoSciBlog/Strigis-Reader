use super::{Profile, Result};
use std::path::Path;
use tauri::AppHandle;

#[cfg(windows)]
pub fn network(_: &AppHandle) -> String {
    connection_kind()
}
#[cfg(windows)]
pub fn connection_kind() -> String {
    use windows::Networking::Connectivity::{NetworkConnectivityLevel, NetworkInformation};
    let Ok(p) = NetworkInformation::GetInternetConnectionProfile() else {
        return "offline".into();
    };
    if p.GetNetworkConnectivityLevel()
        .unwrap_or(NetworkConnectivityLevel::None)
        == NetworkConnectivityLevel::None
    {
        return "offline".into();
    }
    if p.IsWlanConnectionProfile().unwrap_or(false) {
        "wifi"
    } else if p.IsWwanConnectionProfile().unwrap_or(true) {
        "mobile"
    } else {
        "wired"
    }
    .into()
}
#[cfg(windows)]
pub fn schedule(_: &AppHandle, _: &Profile, _: &Path) -> Result<()> {
    Ok(())
}
#[cfg(windows)]
pub fn protect(protect: bool, data: &str) -> Result<String> {
    use base64::prelude::*;
    use windows::{
        Win32::{
            Foundation::{HLOCAL, LocalFree},
            Security::Cryptography::{
                CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
            },
        },
        core::PCWSTR,
    };
    let mut bytes = if protect {
        data.as_bytes().to_vec()
    } else {
        BASE64_STANDARD.decode(data).map_err(|_| "vault")?
    };
    let input = CRYPT_INTEGER_BLOB {
        pbData: bytes.as_mut_ptr(),
        cbData: bytes.len().try_into().map_err(|_| "vault")?,
    };
    let mut output = CRYPT_INTEGER_BLOB::default();
    // DPAPI allocates the result with LocalAlloc. Only copy it while the buffer is alive.
    let result = unsafe {
        if protect {
            CryptProtectData(
                &input,
                PCWSTR::null(),
                None,
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
        } else {
            CryptUnprotectData(
                &input,
                None,
                None,
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
        }
        .map_err(|_| "vault")?;
        let data = std::slice::from_raw_parts_mut(output.pbData, output.cbData as usize);
        let value = data.to_vec();
        data.fill(0);
        let _ = LocalFree(Some(HLOCAL(output.pbData.cast())));
        value
    };
    bytes.fill(0);
    if protect {
        Ok(BASE64_STANDARD.encode(result))
    } else {
        String::from_utf8(result).map_err(|_| "vault")
    }
}
#[cfg(windows)]
pub fn vault(_: &AppHandle, seal: bool, data: &str) -> Result<String> {
    protect(seal, data)
}

#[cfg(target_os = "android")]
mod android {
    use super::*;
    use crate::{
        database,
        storage::Native,
        sync::{CANCEL, RUN, Sql, load, run},
    };
    use jni::{
        JNIEnv,
        objects::{JObject, JString, JValue},
        sys::jboolean,
    };
    use serde_json::{Value, json};
    use std::sync::atomic::Ordering;
    use tauri::Manager;
    pub fn vault(app: &AppHandle, seal: bool, data: &str) -> Result<String> {
        app.state::<Native>()
            .0
            .run_mobile_plugin("vault", json!({"seal":seal,"data":data}))
            .map_err(|_| "vault")
    }
    pub fn network(app: &AppHandle) -> String {
        app.state::<Native>()
            .0
            .run_mobile_plugin("cloudNetwork", json!({}))
            .unwrap_or_else(|_| "offline".into())
    }
    pub fn schedule(app: &AppHandle, p: &Profile, path: &Path) -> Result<()> {
        app.state::<Native>().0.run_mobile_plugin::<bool>("cloudSchedule",json!({"path":path,"id":p.id,"minutes":if p.enabled{p.interval}else{0},"wifi":p.wifi}))
            .map_err(|_|"schedule").and_then(|ok|super::super::require(ok,"schedule"))
    }
    #[unsafe(no_mangle)]
    pub extern "system" fn Java_io_github_cosciblog_strigisreader_CloudJob_stopSync(
        _: JNIEnv,
        _: JObject,
    ) {
        CANCEL.store(true, Ordering::Release);
    }
    #[unsafe(no_mangle)]
    pub extern "system" fn Java_io_github_cosciblog_strigisreader_CloudJob_doSync(
        mut env: JNIEnv,
        service: JObject,
        path: JString,
        id: JString,
        network: JString,
    ) -> jboolean {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<()> {
            let _guard = RUN.try_lock().map_err(|_| "busy")?;
            CANCEL.store(false, Ordering::Release);
            let path: String = env.get_string(&path).map_err(|_| "database")?.into();
            let id: String = env.get_string(&id).map_err(|_| "database")?.into();
            let network: String = env.get_string(&network).map_err(|_| "offline")?.into();
            if !Path::new(&path).is_file() {
                return Ok(());
            }
            if let Some(dir) = Path::new(&path).parent() {
                crate::diagnostics::journal::initialize(dir);
            }
            let _task = crate::diagnostics::performance::time("background");
            let mut db = database::open(Path::new(&path)).db()?;
            let Ok((p, _, blob)) = load(&db, &id) else {
                return Ok(());
            };
            if !p.enabled || p.interval == 0 {
                return Ok(());
            }
            let arg = env.new_string(blob).map_err(|_| "vault")?;
            let response = env
                .call_method(
                    &service,
                    "unlock",
                    "(Ljava/lang/String;)Ljava/lang/String;",
                    &[JValue::Object(&arg)],
                )
                .and_then(|r| r.l())
                .map_err(|_| "vault")?;
            let secret: String = env
                .get_string(&JString::from(response))
                .map_err(|_| "vault")?
                .into();
            run(&mut db, &id, Value::Null, false, &network, &|_| {
                Ok(secret.clone())
            })
            .map(|_| ())
        }));
        if matches!(result, Ok(Ok(()))) {
            crate::diagnostics::journal::capture("debug", "android.job_finished");
        } else {
            crate::diagnostics::journal::capture("error", "android.job_failed");
        }
        u8::from(matches!(
            result,
            Ok(Err("busy"
                | "network"
                | "temporary"
                | "timeout"
                | "changed"
                | "offline"))
        ))
    }
}
#[cfg(target_os = "android")]
pub use android::*;
