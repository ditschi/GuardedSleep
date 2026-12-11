<script lang="ts">
  import type { WebTalkState } from "../lib/contract";
  import TalkButton from "../lib/ui/TalkButton.svelte";
  import TalkStatus from "../lib/ui/TalkStatus.svelte";
  import type { TalkHint, TalkView } from "../lib/ui/talk-view";
  import type { ElapsedMs } from "../lib/time";

  /** Test only: the talk tile and its status lines wired the way the monitor screen wires them. */
  type Props = {
    talk: TalkView;
    web: WebTalkState;
    nowMs: ElapsedMs;
    nowWallMs: number;
    onpress: () => void;
    onrelease: () => void;
    onkeeplisten: () => void;
    onstoplisten: () => void;
  };

  let { talk, web, nowMs, nowWallMs, onpress, onrelease, onkeeplisten, onstoplisten }: Props =
    $props();
  let hint = $state<TalkHint | null>(null);
</script>

<TalkButton {talk} {web} {nowMs} {nowWallMs} {onpress} {onrelease} bind:hint />
<TalkStatus {talk} {web} {nowMs} {hint} {onkeeplisten} {onstoplisten} />
