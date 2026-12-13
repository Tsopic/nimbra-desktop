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
    <strong>Türkçe</strong> ·
    <a href="README.md">Diğerleri</a>
  </p>

  <p><strong>Işık hızında e-posta. Fazlalık yok.</strong></p>

  <p>
    macOS, Windows ve Linux için yerel bir e-posta istemcisi: Rust ile yazıldı, <a href="https://www.gpui.rs">GPUI</a> ile GPU üzerinde çiziliyor.<br />
    Her işlem tek tuş, postalarınız bilgisayarınızda kalır ve içinde istemediğiniz hiçbir şey yoktur.
  </p>

  <p>
    <img src="https://img.shields.io/badge/macOS-12%2B-black?style=flat&logo=apple" alt="macOS 12 veya üstü" />
    <img src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011-0078d4?style=flat" alt="Windows 10 ve 11" />
    <img src="https://img.shields.io/badge/Linux-Ubuntu%2024.04%2B-e95420?style=flat&logo=linux&logoColor=white" alt="Linux: Ubuntu 24.04 veya üstü" />
    <img src="https://img.shields.io/badge/Rust-2024-b7410e?style=flat&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/UI-GPUI-8b7cff?style=flat" alt="GPUI" />
    <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-3da639?style=flat" alt="MIT lisansı" /></a>
    <a href="https://nimbra.me/discord"><img src="https://img.shields.io/badge/chat-Discord-5865F2?style=flat&logo=discord&logoColor=white" alt="Discord" /></a>
  </p>

  <p>
    <a href="https://nimbra.me"><strong>nimbra.me</strong></a> ·
    <a href="#features">Özellikler</a> ·
    <a href="#install">Kurulum</a> ·
    <a href="#keys">Tuşlar</a> ·
    <a href="#privacy">Gizlilik</a> ·
    <a href="../../docs/guide.md">Kılavuz</a> ·
    <a href="../../CONTRIBUTING.md">Katkıda bulunma</a> ·
    <a href="https://nimbra.me/discord">Discord</a>
  </p>
</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/showcase-dark.png" />
    <img src="../../.github/assets/showcase-light.png" alt="Nimbra penceresi: bölünmüş gelen kutusu, posta kutuları ve etiketlerle kenar çubuğu, görüşme listesi ve açık bir e-posta." width="100%" />
  </picture>
</p>

<a id="features"></a>

## Özellikler

- **Doğası gereği hızlı.** GPU üzerinde çizilen yerel Rust, Electron yok. Doğrudan postalarınızla açılır.
- **Her şey için tek tuş.** `E` bitti, `H` ertele, `R` yanıtla, `/` ara ve `⌘K` her işlemi bulur.
- **Tüm hesaplar tek gelen kutusunda.** Gmail, Microsoft, IMAP ve JMAP, hepsinde tek bir aramayla.
- **Bölünmüş gelen kutusu.** Gmail’in Birincil, Güncellemeler, Promosyonlar ve Sosyal sekmeleri, her biri kendi sayacıyla.
- **Erteleme ve anımsatıcılar,** göndermeyi geri alma ve daha sonra gönderme, her hesapta.
- **Postalarınız bilgisayarınızda kalır,** şifrelenmiş olarak, ve çevrimdışı da çalışır.
- **Asistanınızla çalışır.** Claude, Cursor ya da herhangi bir MCP uygulaması, izin verdiğiniz hesaplarda.
- **Açık ve koyu,** e-postalar da uyumlu şekilde koyulaşır.
- **Sizin dilinizi konuşur,** sisteminizin dilini izleyerek.

[Yapabildiği her şey](../../docs/guide.md#features)

## Hesaplar

| Hesap | Nimbra nasıl bağlanır |
| --- | --- |
| Gmail, Google Workspace | Google Nimbra’yı incelerken bir [uygulama parolası](https://nimbra.me/help/app-passwords#gmail) ile IMAP ve SMTP; daha önce Google ile oturum açmış hesaplar Gmail API’yi kullanmaya devam eder |
| Outlook.com, Hotmail, Microsoft 365 | Microsoft ile oturum açarak IMAP ve SMTP (OAuth, XOAUTH2) |
| Fastmail, Stalwart, herhangi bir JMAP sunucusu | API belirteci veya parola ile JMAP |
| iCloud, Yahoo, Zoho, diğerleri | Parola veya uygulama parolası ile IMAP ve SMTP |

Sunucu desteklediğinde yeni postalar anında gelir (IMAP IDLE, JMAP push) ve yalnızca değişenler alınır (CONDSTORE). Parolalar ve oturum bilgileri sisteminizin anahtar zincirinde kalır. Henüz desteklenmeyenler: POP3 ve EWS veya ActiveSync üzerinden Exchange sunucuları. Ayrıntılar [Postanızı bağlama](../../docs/accounts.md) sayfasında.

<a id="install"></a>

## Kurulum

- **Mac** (macOS 12+): [`Nimbra.dmg`](https://nimbra.me/download) veya `brew install --cask nimbra-mail/tap/nimbra`
- **Windows** (10 ve 11): [`Nimbra-Setup.exe`](https://github.com/nimbra-mail/desktop/releases/latest). Windows bilinmeyen bir yayımcı konusunda uyarabilir: önce **Ek bilgi**, ardından **Yine de çalıştır** seçeneğini seçin.
- **Linux** (Ubuntu 24.04+, Debian; x86_64 ve arm64): `sudo apt install ./nimbra_<version>_<arch>.deb`

Nimbra üç sistemde de kendini günceller. Alfa aşamasındadır: pürüzler bekleyin. [Postanızı bağlama](../../docs/accounts.md) Gmail, Microsoft, IMAP ve JMAP’i anlatır, [CHANGELOG.md](../../CHANGELOG.md) yenilikleri içerir, [Nimbra’yı geliştirme](../../docs/development.md) ise uygulamayı kendiniz nasıl derleyeceğinizi gösterir.

<a id="keys"></a>

## Tuşlar

| Tuş | İşlem |
| --- | --- |
| `J` / `K` | Sonraki / önceki görüşme |
| `E` | Bitti olarak işaretle |
| `H` | Ertele |
| `R` / `C` | Yanıtla / yeni ileti |
| `/` | Ara |
| `⌘K` | Yazarak herhangi bir işlem |
| `?` | Tüm kısayollar |

Her tuş **Ayarlar › Kısayollar** bölümünden değiştirilebilir. Tam liste [docs/keys.md](../../docs/keys.md) içinde.

<a id="privacy"></a>

## Gizlilik

- **Nimbra sunucusu yok.** Nimbra doğrudan posta sunucularınızla konuşur.
- **Diskte şifreli,** oturum bilgileri ve anahtar Anahtar Zinciri’nde (Windows’ta Kimlik Bilgileri Yöneticisi’nde, Linux’ta oturum açma anahtarlığında).
- **Kilitli e-postalar:** betik yok, görseller dışında uzaktan hiçbir şey yok ve okuyucuda görseller yalnızca siz istediğinizde.
- **Asistanlar yalnızca siz istediğinizde.** Varsayılan olarak kapalı ve yalnızca yerel; bir asistanın okuduğu postalar onun sağlayıcısına gider.
- **Yalnızca anonim kullanım sayıları:** her gün kaç bilgisayarın Nimbra’yı açtığı, uygulama ve sistem sürümüyle birlikte. Sizinle veya postalarınızla ilgili hiçbir şey yok. **Ayarlar › Gizlilik ve Güvenlik** bölümünden kapatabilirsiniz; kodun tamamı [`src/usage.rs`](../../src/usage.rs).

Telemetri olayı dahil her ayrıntı [Gizlilik ve güvenlik](../../docs/privacy.md) sayfasında.

## Belgeler

- [Nimbra’yı kullanma](../../docs/guide.md): okuma, düzenleme, erteleme, engelleme, yazma
- [Klavye kısayolları](../../docs/keys.md)
- [Postanızı bağlama](../../docs/accounts.md)
- [Gizlilik ve güvenlik](../../docs/privacy.md)
- [Asistanlar (MCP)](../../docs/assistants.md)
- [Nimbra’yı geliştirme](../../docs/development.md) ve [test etme](../../docs/testing.md)

## Katkıda bulunma

Hata düzeltmeleri memnuniyetle karşılanır; daha büyük şeyler için önce bir tartışma başlatın. [CONTRIBUTING.md](../../CONTRIBUTING.md) nasıl çalıştırılacağını ve iyi bir değişikliğin neye benzediğini, [Çeviriler](../../CONTRIBUTING.md#translations) ise çeviriye nasıl yardım edebileceğinizi anlatır. Bir güvenlik sorunu mu buldunuz? Gizli olarak bildirin: [SECURITY.md](../../SECURITY.md) dosyasına bakın. Sorularınız veya fikirleriniz mi var? [Discord](https://nimbra.me/discord)’da bizimle konuşun.

## Lisans

[MIT](../../LICENSE)
