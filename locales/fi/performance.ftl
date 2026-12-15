settings-performance = Suorituskyky
settings-performance-detail = Ajat ja lukumäärät Nimbran avaamisesta lähtien. Säilytetään vain muistissa, ei koskaan tallenneta tai lähetetä.
settings-performance-startup = Käynnistys
settings-performance-account-switch = Tilin vaihto
settings-performance-folder-switch = Kansion vaihto
settings-performance-thread-load = Keskustelun lataus
settings-performance-push-refresh = Push-ilmoituksesta päivitykseen
settings-performance-times = { $n ->
    [one] { $count } kerta
   *[other] { $count } kertaa
}
settings-performance-slowest = { $count }, hitain { $max }
settings-performance-percentiles = p50 { $p50 } · p95 { $p95 }
settings-performance-none = Ei vielä
settings-performance-under-ms = <1 ms
settings-performance-ms = { $ms } ms
settings-performance-seconds = { $s } s
settings-performance-cache = Välimuistin osumaprosentti
settings-performance-cache-detail = { $hits } / { $lookups } hakua löytyi tältä laitteelta
settings-performance-percent = { $percent }%
settings-performance-jmap = JMAP-pyynnöt
settings-performance-jmap-detail = HTTP { $http } · WebSocket { $websocket } · Blob-lataukset { $blobs }
