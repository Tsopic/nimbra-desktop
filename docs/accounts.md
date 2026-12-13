# Connecting your mail

Nimbra works with Gmail and Google Workspace, Outlook.com and Microsoft 365, Fastmail and any JMAP server, and any IMAP account. Add one from the welcome screen, or later from **Settings › Accounts**.

- [Gmail](#gmail)
- [Gmail while Google reviews Nimbra](#gmail-while-google-reviews-nimbra)
- [Other providers](#other-providers)
- [Several accounts](#several-accounts)

## Gmail

The builds on the Releases page sign in to Google and Microsoft as they are. The steps below are for building Nimbra yourself.

1. In Google Cloud Console, create a project, enable the Gmail API, and create an OAuth client of type "Desktop app". Keep the consent screen in Testing mode and add yourself as a test user.
2. Put the client in `~/.config/nimbra/oauth.env` (mode 600), never in the repo:

   ```sh
   NIMBRA_GOOGLE_CLIENT_ID=...
   NIMBRA_GOOGLE_CLIENT_SECRET=...
   ```

3. `cargo run`, then click **Google** on the welcome screen (or, while [Google's sign-in is closed to new accounts](#gmail-while-google-reviews-nimbra), **Use Google sign-in** under the Gmail form). Google opens in your browser.

Nimbra asks for the `gmail.modify` scope only. It covers reading, archiving, labelling and sending; it does not allow permanent deletion (the first permanent delete in Trash asks Google for that permission, and every one asks for confirmation). Nimbra sends only when you press Send. Signing in again takes only that same Google account: another one picked in the browser is refused before anything is saved.

Your Google profile photo comes from the People API (turn it on in your Cloud project), which tells your own photo from the letter Google draws.

### Account pictures

Each account shows a picture in the sidebar, the composer's From and Settings: the one you chose, else your provider's profile photo (Google's, or Microsoft's for Outlook and Microsoft 365), else the photo on your own card in Apple Contacts when it lists the account's address and [Apple Contacts](#apple-contacts) is on (read on this Mac; Gravatar is then not asked), else the Gravatar of your address while **Gravatar** is on in **Settings › Appearance › Profile Pictures**, else your initial. Click an account's picture in **Settings › Accounts** to choose one of your own: a PNG, JPEG, GIF or WebP of at most 1 MB for that account, kept encrypted on this Mac, sent nowhere, and kept when you clear the mail kept on this Mac. Hovering a chosen picture shows an × in place of the provider's badge, which removes it and shows the provider's again. A Microsoft account signed in before Nimbra asked for your profile shows its photo once you sign in to it again: **Sign in again** in its row opens Microsoft in your browser, from the main window.

Your own mail wears your account's picture: in Sent, Drafts and anything waiting to be sent, and on your own messages in a conversation. Mail that arrives with your address in its From shows it only when it passed DMARC, so a forged message from "you" never looks like yours. This uses what is already on this Mac: nothing is asked of the network for it.

## Gmail while Google reviews Nimbra

Nimbra's Gmail sign-in asks for restricted scopes, so Google reviews it (and a yearly CASA security assessment) before it is open to everyone. Until that's done, Google lets at most **100 people ever** grant Nimbra access. The cap covers the project's whole life and never resets: anyone who signs in once keeps their place, including test accounts. In December 2026 it stood at 97 of 100. Once it's full, Google shows its own "reached its user cap" page and never sends the browser back to Nimbra.

So new Gmail accounts are added with an [app password](https://nimbra.me/help/app-passwords#gmail), over IMAP and SMTP, while `GOOGLE_SIGN_IN_FOR_NEW` in `src/add_account.rs` is `false`:

- **Welcome screen.** With no account yet, it shows the same cards as Add account: **Google** opens the Gmail form, **Microsoft** opens Microsoft's sign-in, and **Another address** opens the form for any other address. Back (or Escape) on a form returns to the cards.
- **Add account.** The **Google** card opens the Gmail form instead of Google's page: the address, an **App password** field and a **How?** link to the steps. Gmail's servers are known, so none are asked for. **Back** goes back to the cards. Settings › Accounts › Add account works the same way.
- **A Gmail address with no password** asks for the app password, with **How?**, instead of opening Google's page.
- **Signed in with Google before?** Under the Gmail form, **Use Google sign-in** opens Google's page as before. Someone who has granted Nimbra access before takes no new place under the cap. While Nimbra waits on Google's page from the welcome screen, **Stuck on Google's page? Use an app password** gives up on it and opens the Gmail form.
- **Sign in again** for an account that signed in with Google keeps using Google's page: it's already counted.

App passwords need 2-Step Verification on. Work and school accounts, accounts with Advanced Protection, and accounts that use only security keys can't make one, so a new Google Workspace account can't be added until the review is done.

Keep the last places for Google and the CASA lab, which may need to sign in during the review: test with accounts that have signed in before. When Google has verified Nimbra, set `GOOGLE_SIGN_IN_FOR_NEW` to `true`. The Google card, the welcome screen and a Gmail address with no password go back to Google's page, and this section can go.

## Other providers

**Add account** takes Google, or any address with a password (Zoho, iCloud, Fastmail, Yahoo, a company's own server). A Gmail or Google Workspace address can also be added this way with an [app password](https://myaccount.google.com/apppasswords), over IMAP and SMTP; Nimbra says so if Google wants one rather than your Google password. Yahoo and AOL take only an app password, never the account's own; when theirs is turned down, Nimbra says so, and its **How?** link opens [the steps for each provider](https://nimbra.me/help/app-passwords). Nimbra finds the servers from the address (or you type them), checks that both take the password, and keeps the password in the keychain. A custom domain hosted at Google, Microsoft or Zoho is recognised from its mail (MX) records.

Fastmail, and any server with JMAP (Stalwart and others), has its own card. Fastmail takes the address and an API token in place of the password ([Fastmail's page for one](https://app.fastmail.com/settings/security/tokens); give it Mail, and Email submission to send). Other servers take your password, or an app password or API key where the server makes them, all in the one field. Nimbra finds the JMAP session from the address: Fastmail's for its domains and for a domain whose mail Fastmail runs, else where the domain's `_jmap._tcp` record points, the domain's own `.well-known/jmap`, or its `mail.` server. It checks that the token or password can read and send as that address, and keeps it in the keychain. Under the form, **Use IMAP instead** (**Use a password instead** for Fastmail) adds the account over IMAP. An address with JMAP typed under **Another address** with no password goes to the same form; with a password it is added over IMAP, as before. To change a password or API key, open **Settings › Accounts**, select the pencil and choose **Update credentials**. For Fastmail, choose **New token**.

Such an account's folders are its labels and archiving moves to its Archive folder. New mail arrives at once where the server can say so (IMAP IDLE), and only what changed is asked for (CONDSTORE).

Opening **Settings › Accounts** checks eligible password-based IMAP accounts for JMAP. Select the up arrow beside an available account or use **Sign-in › Protocol** on the account’s page to check again and switch. No credentials are sent during discovery. Close drafts for the account you are switching and finish queued work, scheduled sends and snoozes first. Sign in to switch. After the switch, the account keeps its place, aliases and signatures, the IMAP sign-in and the mail kept for it are removed from this device, and Nimbra downloads the mail again. If you use Assistants, grant access again for the switched account.

Outlook.com, Hotmail and Microsoft 365 sign in with Microsoft in the browser (the **Microsoft** card in Add account). That needs `NIMBRA_MICROSOFT_CLIENT_ID` (an app registered with Microsoft) in `~/.config/nimbra/oauth.env`; the sign-in is kept in the keychain, and IMAP and SMTP use it (XOAUTH2).

## JMAP on Stalwart

For browser sign-in, register a public native client on your server with authorization code, S256 PKCE, refresh tokens and a loopback redirect to `http://127.0.0.1:<port>/` that accepts a temporary port. Set `NIMBRA_JMAP_CLIENT_ID` in the environment or `~/.config/nimbra/oauth.env` to its client ID. No client secret is needed. Reopen the JMAP form to see **Sign in with your browser**. Switching an existing IMAP account still uses a password or API key. Passwords and API keys still work without this setup.

The authorization server must advertise HTTPS endpoints on the JMAP session origin, mail and offline access. Nimbra also asks for contacts, calendars and settings when advertised. Mail updates use secure WebSocket push on the API host and port when available, with an event stream as an alternative. The proxy must forward the WebSocket upgrade and `jmap` subprotocol. Small, bounded metadata reads can share the WebSocket. Writes, message bodies and attachments use HTTPS.

Open the account in **Settings › Accounts** to check the connection, the last sync and, when available, server storage. **Live updates in the background** lets this account react to pushes while another account is selected. The selected account listens automatically when supported. A listening connection has sent its subscription. **Last push with new mail** means a push matched new unread inbox mail.

The account shows tools supported by its server. Granting access to a mailbox requires the recipient’s server Principal ID. Contacts and Calendar refresh when changes arrive and wait for an in-progress edit to finish. [External notification bridges](push-bridge.md) are optional and require a separate relay.

Select the primary account in **Settings › Accounts**:

- **Find mailboxes** lists mail accounts shared with you. Open one to add it to the account switcher with its own local mail store. It uses the owner's sign-in. Its display name is not a sending address: Nimbra checks the mailbox's own identities before enabling composition. Open it again here after a change to its sending permissions. Remove shared entries before removing the owner. Settings backups omit them; discover them again after restoring.
- **Contacts** edits the name and first email address and phone number without replacing other fields. These address books are separate from Apple Contacts.
- **Calendar** shows the last seven days and next 90 days. New events use local time, an IANA zone and a duration such as `PT30M`. Changes can notify participants. Use **Refresh** to fetch changes made elsewhere. Contacts show up to 200 per book and the agenda shows up to 200 per calendar.
- **Server settings** lets you validate, save and activate Sieve scripts, change your vacation message and check quotas. Saving a new script does not activate it. Vacation edits preserve existing dates and subject.

Availability depends on server capabilities and the permissions of your sign-in.

## Apple Contacts

**Settings › Privacy & Security › Apple Contacts** is off until you turn it on. Turning it on asks macOS for permission to read your contacts, the first time only. While it is on, Nimbra uses their names, addresses and photos to suggest people as you write, to find them in search, and to show their photo on mail that passed DMARC; the photo on your own card becomes an account's picture when its provider has none. Contacts are read on this Mac and never sent anywhere; Nimbra never syncs contacts from Google, Microsoft or any other server. They are read again moments after Contacts changes, and when Nimbra comes to the front (every 15 minutes at most).

The row says how many contacts are kept, or what is wrong in a full sentence: if macOS was told no, **Open System Settings** goes to Privacy & Security › Contacts to allow it; if they could not be read, **Try Again** reads them again. What Nimbra keeps from your contacts is encrypted like your mail, and deleted when you turn the switch off, when you take the permission away in System Settings, when you choose **Clear mail kept on this Mac** in Privacy & Security, and when you sign out of your last account (the last two also turn the switch off).

## Several accounts

Switch from the Accounts list in the sidebar. Each account has its own sign-in in the keychain and its own encrypted store and key; Sign out removes only that account. Signing out of, or removing, a Google account also ends Nimbra's access at Google, so Nimbra leaves the Third-party apps list in your Google Account (on every Mac where that Google account is in Nimbra, which then asks to sign in again). With several accounts, **Settings › Composing › Send new messages from** picks the account a new message is written from on All inboxes and from links in other apps (the first account until you pick one); its profile is at the bottom of the sidebar. In a single account, a new message is from that account's own address. Drag an account by its handle in Settings › Accounts to change the order the sidebar and From list them in.

With two or more accounts the sidebar adds **All inboxes**: every account's inbox merged, newest first, loading further as you scroll. Every account is checked for new mail and notifies, snoozes and scheduled sends run for all of them, and the Dock badge counts them all. In All inboxes, actions and replies go to the message's own account; labels stay per account.
