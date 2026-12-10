## MODIFIED Requirements

### Requirement: Noise pause is bounded and shown

The noise-detection pause of a talk SHALL never last longer than the talk limit plus the tail, all talk pauses together SHALL stay within the budget of `talk-back` "Talk budget", and every trusted parent SHALL see that noise detection is paused while it lasts.

#### Scenario: Other parent during a talk

- **WHEN** parent A talks and parent B is connected
- **THEN** B sees that noise detection is paused while A talks, and the note disappears after the tail
