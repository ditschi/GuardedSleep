<script lang="ts">
  import { t } from "../i18n/store";

  /** The warning for a setting without sound; the parent is assumed to be awake. */
</script>

<div class="gs-notice" data-level="warn" role="status" data-testid="alert_risky_warning">
  <div class="gs-notice__text">
    <p class="gs-notice__title">{$t("native.ui.alertSetting.riskyTitle")}</p>
    <p class="gs-notice__body">{$t("native.ui.alertSetting.riskyBody")}</p>
  </div>
</div>
