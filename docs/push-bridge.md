# External notification bridge

The account’s External notification bridge window manages RFC 8620 §7
PushSubscription objects. It is opt-in. Opening the window only lists remote
subscriptions; it never creates or verifies one automatically. Shared accounts
are excluded. No account or deployed bridge was contacted during development.

## Prerequisites and setup

Operate or trust an HTTPS relay that implements RFC 8620 PushVerification and
StateChange delivery. Configure that relay’s device notification destination
separately. Nimbra contains no relay, background desktop daemon, APNs signing
keys, Apple entitlement, or mobile device registration service. A closed desktop
cannot display notifications by itself. A relay needs its own APNs/FCM/Web Push
credentials and a compatible device client, or another notification service.

1. Get an HTTPS endpoint from the relay. The URL can contain an opaque routing
   token; Nimbra hides the field and never logs or persists the URL.
2. Optionally get the relay’s RFC 8291 `p256dh` (65-byte uncompressed P-256 public
   key) and `auth` (16-byte authentication secret), base64url without padding.
   Supply both or neither. The relay retains its private key and decrypts RFC
   8188/8291 `aes128gcm` messages. Nimbra forwards the keys to the JMAP server;
   it does not implement a push receiver. Input checks validate key encoding
   and shape; the server must validate the elliptic-curve point.
3. Explicitly allow disclosure of account/state metadata, then register. Mail
   bodies are not requested in push notifications; metadata still identifies
   account activity. Encryption protects the payload to the relay, which can
   read it. HTTPS alone exposes readable metadata to the relay.
4. Obtain the PushVerification code through your relay’s trusted management
   channel. Select the subscription and enter the code. Never enter your mail
   password or API token here. The mail credential goes only to the JMAP server.
5. Refresh to see the server-assigned expiry. Select and revoke unwanted
   subscriptions; revocation requires confirmation and a fresh ownership check.

Only Email and Mailbox state changes are requested. PushSubscription is scoped
to the authenticated user, so requests omit accountId and use the core JMAP
capability alone. The relay must handle user-scoped notifications appropriately.

## Ownership and lifecycle

A random deviceClientId is saved before registration in the encrypted account
store. Listings are filtered by it, and verification/revocation recheck it.
Other clients’ subscriptions are never shown or revoked. This identifier is a
local ownership guard, not a server authorization boundary. Do not copy that
store to another installation while using push. Resetting/deleting the store or
signing out loses this identity; revoke first, or use the provider’s management
interface to remove orphaned subscriptions. Device destinations must also be
removed separately at the relay. Revocation cannot retract delivered messages.

No remote registration retries, automatic renewal, startup registration, or
sign-out revocation occur. A server may cap the expiry; renew manually by
registering/verifying a replacement and revoking the old subscription. After an
ambiguous failure, refresh before retrying to avoid duplicate subscriptions.
The list deliberately omits verification codes and URLs and does not claim
a delivery status. A null expiry is shown as “No expiry”. Test delivery through
the relay/device service. Server support varies, including encrypted delivery.
