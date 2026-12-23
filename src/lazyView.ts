import { type Component, defineAsyncComponent, defineComponent, h } from "vue";
import { useI18n } from "vue-i18n";

const loading = defineComponent({
  setup() {
    const { t } = useI18n();
    return () => h("p", { role: "status" }, t("read.loading"));
  },
});
const unavailable = defineComponent({
  inheritAttrs: false,
  setup() {
    const { t } = useI18n();
    return () => h("p", { role: "alert", class: "warning" }, t("viewUnavailable"));
  },
});

// Keep the shell usable if a local module fails to load. Reopening its route retries it.
export function lazyView<T extends Component>(loader: () => Promise<{ default: T }>) {
  return defineAsyncComponent<T>({
    loader,
    loadingComponent: loading,
    errorComponent: unavailable,
  });
}
