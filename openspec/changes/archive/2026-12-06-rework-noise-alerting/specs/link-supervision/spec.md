## REMOVED Requirements

### Requirement: Noise escalation timer

**Reason**: The discreet escalation from vibration to sound is replaced by the alert sequence of `parent-alerts`: the alert setting gives each channel its own delay (Off / Now / 30 s / 1 min), the core emits `alert_channel_due` per channel, and only Pause and Listen are reactions. `set_noise_escalation` and `noise_escalated` are removed from the core, the bindings and both platforms.

**Migration**: A stored escalation delay is dropped on first start; a stored "Vibrate only" style becomes the preset "Vibrate only" (design D7). Noise events keep their lifecycle (requirement "Noise event lifecycle in the core").
