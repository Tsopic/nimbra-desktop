# The sidebar: its top bar, mailboxes, labels and the footer.

## The top bar's buttons (tooltips)

sidebar-toggle = Näytä tai piilota sivupalkki
sidebar-back = Takaisin
sidebar-forward = Eteenpäin
sidebar-check-mail = Tarkista uudet viestit

## Offline

sidebar-offline = Offline
# The Offline pill when changes or mail wait to go out; $n is how many.
sidebar-offline-waiting = Offline · { $n } odottaa
sidebar-offline-detail = Muutokset säilytetään ja lähetetään, kun yhteys palaa

## Search field

sidebar-search = Hae viesteistä
sidebar-clear-search = Tyhjennä haku

## Section titles, drawn in capitals

sidebar-section-split = JAETUT SAAPUNEET
sidebar-section-accounts = TILIT
sidebar-section-mailbox = POSTILAATIKKO
sidebar-section-labels = TUNNISTEET
# The labels section of an IMAP account, whose labels are folders.
sidebar-section-folders = KANSIOT

## Rows

sidebar-all-inboxes = Kaikki saapuneet
# A row standing for a section's hidden mailboxes; $n is how many.
sidebar-hidden = { $n } piilotettu
sidebar-hide-again = Piilota taas
sidebar-new-label = Uusi tunniste
sidebar-new-folder = Uusi kansio
# Tooltips on a label's arrow, which folds the labels nested in it away or back.
sidebar-show-labels-inside = Näytä sisemmät tunnisteet
sidebar-show-folders-inside = Näytä sisemmät kansiot
sidebar-hide-labels-inside = Piilota sisemmät tunnisteet
sidebar-hide-folders-inside = Piilota sisemmät kansiot

## The sample mailbox's Split Inbox and labels

sidebar-demo-team = Tiimi
sidebar-demo-calendar = Kalenteri
sidebar-demo-newsletters = Uutiskirjeet
sidebar-demo-other = Muut
sidebar-demo-product = Tuote
sidebar-demo-design = Suunnittelu
sidebar-demo-finance = Talous
sidebar-demo-travel = Matkat
# The Settings row's second line in the sample mailbox.
sidebar-demo-accounts = Työ · 3 tiliä

## Updates, above Settings

# The update card's button.
sidebar-update-restart = Käynnistä uudelleen
sidebar-update-install = Päivitä
# $version is the new version's number, such as 1.4.0.
sidebar-update-ready = Nimbra { $version } on valmis
sidebar-update-available = Nimbra { $version } on saatavilla
sidebar-update-restart-detail = Päivitä käynnistämällä Nimbra uudelleen
sidebar-update-install-detail = Asenna päivitys
# $version is the version just installed.
sidebar-just-updated = Nimbra päivitettiin versioon { $version }
sidebar-read-changelog = Lue muutosloki
sidebar-open-release-notes = Avaa julkaisutiedot
sidebar-dismiss = Hylkää

## The Settings row at the bottom

sidebar-settings = Asetukset
# Under every account's mailboxes: how many accounts there are.
sidebar-accounts =
    { $n ->
        [one] { $n } tili
       *[other] { $n } tiliä
    }

## Above Settings while mail is downloaded in the background, for the device: one click
## opens the account's page in Settings › Accounts (Privacy & Security for several).

sidebar-downloading = Ladataan postia
# { $percent } is a whole number, 0 to 100.
sidebar-downloading-percent = { $percent } %
sidebar-downloading-tip = Posti tallennetaan tälle tietokoneelle, jotta sen voi avata ja siitä voi hakea ilman palvelinta
sidebar-downloaded = Posti ladattu

sidebar-polling = Säännöllinen tarkistus
sidebar-push-connecting = Yhdistetään
sidebar-push-retrying = Yhdistetään uudelleen
sidebar-ws-listening = Odotetaan uusia viestejä WebSocket-yhteydellä
sidebar-sse-listening = Odotetaan uusia viestejä SSE-yhteydellä
sidebar-last-inbox-push = Viimeisin push-ilmoitus uusista viesteistä { $time }
sidebar-sync-starting = Synkronoidaan
sidebar-sync-count = { $n ->
    [one] { $count } keskustelu synkronoitu
   *[other] { $count } keskustelua synkronoitu
}
