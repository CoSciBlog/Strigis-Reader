import { onUnmounted, ref, watchEffect } from "vue";
import { usePreferences } from "./preferences";

// Mix toward the foreground until even a near-white or near-black custom color is legible.
export function contrastRatio(a: string, b: string) {
  const luminance = (color: string) =>
    [0.2126, 0.7152, 0.0722].reduce((sum, weight, i) => {
      const n = Number.parseInt(color.slice(1 + i * 2, 3 + i * 2), 16) / 255;
      return sum + weight * (n <= 0.04045 ? n / 12.92 : ((n + 0.055) / 1.055) ** 2.4);
    }, 0);
  const x = luminance(a),
    y = luminance(b);
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
}
function mix(a: string, b: string, ratio: number) {
  return (
    "#" +
    [1, 3, 5]
      .map((i) => {
        const component = (color: string) => Number.parseInt(color.slice(i, i + 2), 16);
        return Math.round(component(a) * (1 - ratio) + component(b) * ratio)
          .toString(16)
          .padStart(2, "0");
      })
      .join("")
  );
}
export function palette(accent: string, dark: boolean, contrast: boolean) {
  const surface = dark ? "#202227" : "#ffffff";
  const foreground = dark ? "#ffffff" : "#000000";
  const selected = mix(surface, accent, dark ? 0.18 : 0.1);
  const panel = mix(surface, accent, dark ? 0.07 : 0.04);
  const background = dark ? "#17191d" : "#fdfdfd";
  const nav = dark ? "#1c1e23" : "#f5f6f8";
  const minimum = contrast ? 7 : 4.5;
  const surfaces = [surface, background, panel, selected, nav];
  let primary = accent;
  for (let i = 1; i <= 20 && surfaces.some((base) => contrastRatio(primary, base) < minimum); i++) {
    primary = mix(accent, foreground, i / 20);
  }
  return { primary, selected, panel, accent, surface, background, nav };
}
export function useTheme() {
  const prefs = usePreferences();
  const media = matchMedia("(prefers-color-scheme: dark)");
  const systemDark = ref(media.matches);
  const update = () => {
    systemDark.value = media.matches;
  };
  media.addEventListener("change", update);
  onUnmounted(() => media.removeEventListener("change", update));
  watchEffect(() => {
    const { theme, fontSize, density, reducedMotion, highContrast, accent } = prefs.settings;
    const dark = theme === "system" ? systemDark.value : theme === "dark";
    const root = document.documentElement;
    root.dataset.theme = dark ? "dark" : "light";
    root.dataset.density = density;
    root.classList.toggle("reduce", reducedMotion);
    root.classList.toggle("contrast", highContrast);
    root.style.fontSize = `${fontSize}%`;
    for (const [name, value] of Object.entries(palette(accent, dark, highContrast))) {
      root.style.setProperty(`--${name}`, value);
    }
  });
}
