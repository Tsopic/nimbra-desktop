settings-performance = Ytelse
settings-performance-detail = Tider og antall siden Nimbra ble åpnet. Beholdes bare i minnet, lagres eller sendes aldri.
settings-performance-startup = Oppstart
settings-performance-account-switch = Kontobytte
settings-performance-folder-switch = Mappebytte
settings-performance-thread-load = Innlasting av samtale
settings-performance-push-refresh = Fra push til oppdatering
settings-performance-times = { $n ->
    [one] { $count } gang
   *[other] { $count } ganger
}
settings-performance-slowest = { $count }, tregest { $max }
settings-performance-percentiles = p50 { $p50 } · p95 { $p95 }
settings-performance-none = Ingen ennå
settings-performance-under-ms = <1 ms
settings-performance-ms = { $ms } ms
settings-performance-seconds = { $s } s
settings-performance-cache = Treffrate i hurtigbuffer
settings-performance-cache-detail = { $hits } av { $lookups } oppslag funnet på denne enheten
settings-performance-percent = { $percent }%
settings-performance-jmap = JMAP-forespørsler
settings-performance-jmap-detail = HTTP { $http } · WebSocket { $websocket } · Blob-nedlastinger { $blobs }
