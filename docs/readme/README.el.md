<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/icon-dark.png" />
    <img src="../../.github/assets/icon-light.png" alt="Nimbra" width="128" height="128" />
  </picture>

  <h1>Nimbra</h1>

  <p>
    <a href="../../README.md">English</a> ·
    <a href="README.es.md">Español</a> ·
    <a href="README.de.md">Deutsch</a> ·
    <a href="README.fr.md">Français</a> ·
    <a href="README.pt-BR.md">Português (Brasil)</a> ·
    <a href="README.ru.md">Русский</a> ·
    <a href="README.ja.md">日本語</a> ·
    <a href="README.zh-Hans.md">简体中文</a> ·
    <strong>Ελληνικά</strong> ·
    <a href="README.md">Περισσότερες</a>
  </p>

  <p><strong>Αστραπιαία αλληλογραφία. Χωρίς περιττά.</strong></p>

  <p>
    Ένα εγγενές πρόγραμμα email για macOS, Windows και Linux, γραμμένο σε Rust και σχεδιασμένο στη GPU με το <a href="https://www.gpui.rs">GPUI</a>.<br />
    Κάθε ενέργεια είναι ένα πλήκτρο, η αλληλογραφία σας μένει στον υπολογιστή σας και δεν έχει τίποτα που δεν ζητήσατε.
  </p>

  <p>
    <img src="https://img.shields.io/badge/macOS-12%2B-black?style=flat&logo=apple" alt="macOS 12 ή νεότερο" />
    <img src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011-0078d4?style=flat" alt="Windows 10 και 11" />
    <img src="https://img.shields.io/badge/Linux-Ubuntu%2024.04%2B-e95420?style=flat&logo=linux&logoColor=white" alt="Linux: Ubuntu 24.04 ή νεότερο" />
    <img src="https://img.shields.io/badge/Rust-2024-b7410e?style=flat&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/UI-GPUI-8b7cff?style=flat" alt="GPUI" />
    <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-3da639?style=flat" alt="Άδεια MIT" /></a>
    <a href="https://nimbra.me/discord"><img src="https://img.shields.io/badge/chat-Discord-5865F2?style=flat&logo=discord&logoColor=white" alt="Discord" /></a>
  </p>

  <p>
    <a href="https://nimbra.me"><strong>nimbra.me</strong></a> ·
    <a href="#features">Δυνατότητες</a> ·
    <a href="#install">Εγκατάσταση</a> ·
    <a href="#keys">Πλήκτρα</a> ·
    <a href="#privacy">Απόρρητο</a> ·
    <a href="../../docs/guide.md">Οδηγός</a> ·
    <a href="../../CONTRIBUTING.md">Συνεισφορά</a> ·
    <a href="https://nimbra.me/discord">Discord</a>
  </p>
</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/showcase-dark.png" />
    <img src="../../.github/assets/showcase-light.png" alt="Το παράθυρο του Nimbra: η πλαϊνή στήλη με τα διαχωρισμένα εισερχόμενα, τους φακέλους και τις ετικέτες, η λίστα συζητήσεων και ένα ανοιχτό email." width="100%" />
  </picture>
</p>

<a id="features"></a>

## Δυνατότητες

- **Γρήγορο από τη φύση του.** Εγγενές Rust που σχεδιάζεται στη GPU, χωρίς Electron. Ανοίγει κατευθείαν στην αλληλογραφία σας.
- **Ένα πλήκτρο για όλα.** `E` ολοκλήρωση, `H` αναβολή, `R` απάντηση, `/` αναζήτηση, και το `⌘K` βρίσκει οποιαδήποτε ενέργεια.
- **Όλοι οι λογαριασμοί σε ένα σημείο.** Gmail, Microsoft, IMAP και JMAP, με μία αναζήτηση σε όλους.
- **Διαχωρισμένα εισερχόμενα.** Τα Κύρια, Ενημερώσεις, Προωθήσεις και Κοινωνικά του Gmail, το καθένα με τον δικό του μετρητή.
- **Αναβολή και υπενθυμίσεις,** αναίρεση αποστολής και αποστολή αργότερα, σε κάθε λογαριασμό.
- **Η αλληλογραφία σας μένει στον υπολογιστή σας,** κρυπτογραφημένη, και λειτουργεί εκτός σύνδεσης.
- **Συνεργάζεται με τον βοηθό σας.** Claude, Cursor ή οποιαδήποτε εφαρμογή MCP, στους λογαριασμούς που επιτρέπετε.
- **Ανοιχτόχρωμο και σκουρόχρωμο,** με τα email να σκουραίνουν ανάλογα.
- **Μιλά τη γλώσσα σας,** ακολουθώντας τη γλώσσα του συστήματός σας.

[Όλα όσα κάνει](../../docs/guide.md#features)

## Λογαριασμοί

| Λογαριασμός | Πώς συνδέεται το Nimbra |
| --- | --- |
| Gmail, Google Workspace | IMAP και SMTP με [συνθηματικό εφαρμογής](https://nimbra.me/help/app-passwords#gmail) όσο η Google ελέγχει το Nimbra· οι λογαριασμοί που είχαν συνδεθεί παλαιότερα με Google κρατούν το Gmail API |
| Outlook.com, Hotmail, Microsoft 365 | IMAP και SMTP, με σύνδεση μέσω Microsoft (OAuth, XOAUTH2) |
| Fastmail, Stalwart, οποιοσδήποτε διακομιστής JMAP | JMAP, με διακριτικό API ή το συνθηματικό |
| iCloud, Yahoo, Zoho, οποιοσδήποτε άλλος | IMAP και SMTP, με το συνθηματικό ή με συνθηματικό εφαρμογής |

Η νέα αλληλογραφία φτάνει αμέσως όπου το υποστηρίζει ο διακομιστής (IMAP IDLE, JMAP push), και λαμβάνεται μόνο ό,τι άλλαξε (CONDSTORE). Τα συνθηματικά και οι συνδέσεις μένουν στην κλειδοθήκη του συστήματός σας. Δεν υποστηρίζονται ακόμη: το POP3 και οι διακομιστές Exchange μέσω EWS ή ActiveSync. Όλες οι λεπτομέρειες στη [Σύνδεση της αλληλογραφίας σας](../../docs/accounts.md).

<a id="install"></a>

## Εγκατάσταση

- **Mac** (macOS 12+): [`Nimbra.dmg`](https://nimbra.me/download) ή `brew install --cask nimbra-mail/tap/nimbra`
- **Windows** (10 και 11): [`Nimbra-Setup.exe`](https://github.com/nimbra-mail/desktop/releases/latest). Τα Windows μπορεί να προειδοποιήσουν για άγνωστο εκδότη: επιλέξτε **Περισσότερες πληροφορίες** και μετά **Εκτέλεση οπωσδήποτε**.
- **Linux** (Ubuntu 24.04+, Debian· x86_64 και arm64): `sudo apt install ./nimbra_<version>_<arch>.deb`

Το Nimbra ενημερώνεται μόνο του και στα τρία συστήματα. Είναι σε έκδοση alpha: περιμένετε κάποιες ατέλειες. Η [Σύνδεση της αλληλογραφίας σας](../../docs/accounts.md) καλύπτει Gmail, Microsoft, IMAP και JMAP, το [CHANGELOG.md](../../CHANGELOG.md) έχει τα νέα, και η [Ανάπτυξη του Nimbra](../../docs/development.md) εξηγεί πώς να το μεταγλωττίσετε μόνοι σας.

<a id="keys"></a>

## Πλήκτρα

| Πλήκτρο | Ενέργεια |
| --- | --- |
| `J` / `K` | Επόμενη / προηγούμενη συζήτηση |
| `E` | Ολοκλήρωση |
| `H` | Αναβολή |
| `R` / `C` | Απάντηση / νέο μήνυμα |
| `/` | Αναζήτηση |
| `⌘K` | Οποιαδήποτε ενέργεια, πληκτρολογώντας |
| `?` | Όλες οι συντομεύσεις |

Κάθε πλήκτρο αλλάζει από **Ρυθμίσεις › Συντομεύσεις**. Η πλήρης λίστα βρίσκεται στο [docs/keys.md](../../docs/keys.md).

<a id="privacy"></a>

## Απόρρητο

- **Κανένας διακομιστής Nimbra.** Το Nimbra μιλά απευθείας με τους διακομιστές αλληλογραφίας σας.
- **Κρυπτογράφηση στον δίσκο,** με τις συνδέσεις και το κλειδί στην Κλειδοθήκη (στη Διαχείριση διαπιστευτηρίων στα Windows, στην κλειδοθήκη σύνδεσης στο Linux).
- **Θωρακισμένα email:** χωρίς σενάρια, τίποτα απομακρυσμένο εκτός από εικόνες, και στην ανάγνωση εικόνες μόνο όταν τις ζητήσετε.
- **Βοηθοί μόνο όταν το λέτε εσείς.** Απενεργοποιημένοι από προεπιλογή και μόνο τοπικά· η αλληλογραφία που διαβάζει ένας βοηθός πηγαίνει στον πάροχό του.
- **Μόνο ανώνυμες μετρήσεις χρήσης:** πόσοι υπολογιστές ανοίγουν το Nimbra κάθε μέρα, με την έκδοση της εφαρμογής και του συστήματος. Τίποτα για εσάς ή την αλληλογραφία σας. Απενεργοποιήστε τις στις **Ρυθμίσεις › Απόρρητο και ασφάλεια**· το [`src/usage.rs`](../../src/usage.rs) είναι όλος ο κώδικας.

Το [Απόρρητο και ασφάλεια](../../docs/privacy.md) έχει κάθε λεπτομέρεια, μαζί και το συμβάν τηλεμετρίας.

## Τεκμηρίωση

- [Χρήση του Nimbra](../../docs/guide.md): ανάγνωση, οργάνωση, αναβολή, αποκλεισμός, σύνταξη
- [Συντομεύσεις πληκτρολογίου](../../docs/keys.md)
- [Σύνδεση της αλληλογραφίας σας](../../docs/accounts.md)
- [Απόρρητο και ασφάλεια](../../docs/privacy.md)
- [Βοηθοί (MCP)](../../docs/assistants.md)
- [Ανάπτυξη του Nimbra](../../docs/development.md) και [δοκιμές](../../docs/testing.md)

## Συνεισφορά

Οι διορθώσεις σφαλμάτων είναι ευπρόσδεκτες· για οτιδήποτε μεγαλύτερο, ξεκινήστε πρώτα μια συζήτηση. Το [CONTRIBUTING.md](../../CONTRIBUTING.md) εξηγεί πώς να το εκτελέσετε και πώς μοιάζει μια καλή αλλαγή, και οι [Μεταφράσεις](../../CONTRIBUTING.md#translations) πώς να βοηθήσετε στη μετάφραση. Βρήκατε πρόβλημα ασφαλείας; Αναφέρετέ το ιδιωτικά: δείτε το [SECURITY.md](../../SECURITY.md). Ερωτήσεις ή ιδέες; Μιλήστε μαζί μας στο [Discord](https://nimbra.me/discord).

## Άδεια χρήσης

[MIT](../../LICENSE)
