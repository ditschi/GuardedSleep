import type { CoreApi, InviteMailbox } from "@guardedsleep/core-wasm";
import { encodeBase64Url } from "./encoding";
import { mailboxesForUrls } from "./invite-mailboxes";
import { formatLanAddress, isPrivateLanHost, type LanAddress } from "./lan-address";
import { INVITE_VALIDITY_MS, PSK_BYTES } from "./policy";
import { newPendingPairing, type PendingPairing } from "./run-state";
import { elapsedAt, type ElapsedMs } from "../time";

/** What the baby's invite is made from: this page's clock, randomness and mailbox policy. */
export interface InviteOfferInput {
  core: Pick<CoreApi, "buildInvite">;
  urls: string[];
  lan: LanAddress | null;
  withOnlyLocal: (mailboxes: InviteMailbox[]) => InviteMailbox[];
  randomBytes: (length: number) => Uint8Array;
  nowElapsed: ElapsedMs;
  nowWallMs: number;
}

export type InviteOffer =
  { ok: true; text: string; pending: PendingPairing; lanInInvite: boolean } | { ok: false };

/** The code the baby shows and the pending pairing behind it; `ok: false` when no mailbox is left. */
export function buildInviteOffer(input: InviteOfferInput): InviteOffer {
  const { lan, urls, nowElapsed } = input;
  const lanMailboxes: InviteMailbox[] = lan
    ? [{ kind: "lan", url: `ws://${formatLanAddress(lan)}` }]
    : [];
  // The local binary's own loopback mailbox is for this page only: no other device can reach
  // it, and a release core rejects a loopback `l:` entry as a whole invite.
  const shared = input
    .withOnlyLocal(mailboxesForUrls(urls))
    .filter((m) => m.kind !== "lan" || isPrivateLanHost(new URL(m.url).hostname));
  const mailboxes = [...lanMailboxes, ...shared];
  const psk = input.randomBytes(PSK_BYTES);
  const expiresAtS = Math.floor(input.nowWallMs / 1000) + INVITE_VALIDITY_MS / 1000;
  const invite = mailboxes.length ? input.core.buildInvite(psk, mailboxes, expiresAtS) : null;
  const pskB64Url = encodeBase64Url(psk);
  psk.fill(0);
  if (!invite?.ok) return { ok: false };
  const pending = newPendingPairing({
    pskB64Url,
    urls,
    startedAt: nowElapsed,
    expiresAtElapsedMs: elapsedAt(nowElapsed + INVITE_VALIDITY_MS),
    parentSecret: null,
    pinUntilS: expiresAtS,
  });
  return { ok: true, text: invite.text, pending, lanInInvite: lanMailboxes.length > 0 };
}
