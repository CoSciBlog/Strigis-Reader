import { createPinia } from "pinia";
import { createApp } from "vue";
import { createI18n } from "vue-i18n";
import App from "./App.vue";
import { messages } from "./messages";
import "./styles.css";

createApp(App)
  .use(createPinia())
  .use(
    createI18n({
      legacy: false,
      locale: "en",
      fallbackLocale: "en",
      messages,
    }),
  )
  .mount("#app");
