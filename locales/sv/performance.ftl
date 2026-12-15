settings-performance = Prestanda
settings-performance-detail = Tider och antal sedan Nimbra öppnades. Behålls bara i minnet, sparas eller skickas aldrig.
settings-performance-startup = Start
settings-performance-account-switch = Kontobyte
settings-performance-folder-switch = Mappbyte
settings-performance-thread-load = Inläsning av konversation
settings-performance-push-refresh = Från push till uppdatering
settings-performance-times = { $n ->
    [one] { $count } gång
   *[other] { $count } gånger
}
settings-performance-slowest = { $count }, långsammast { $max }
settings-performance-percentiles = p50 { $p50 } · p95 { $p95 }
settings-performance-none = Inga ännu
settings-performance-under-ms = <1 ms
settings-performance-ms = { $ms } ms
settings-performance-seconds = { $s } s
settings-performance-cache = Cacheträffar
settings-performance-cache-detail = { $hits } av { $lookups } uppslag hittades på den här enheten
settings-performance-percent = { $percent }%
settings-performance-jmap = JMAP-begäranden
settings-performance-jmap-detail = HTTP { $http } · WebSocket { $websocket } · Blob-hämtningar { $blobs }
