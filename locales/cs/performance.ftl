settings-performance = Výkon
settings-performance-detail = Časy a počty od otevření Nimbry. Uchovávají se pouze v paměti, nikdy se neukládají ani neodesílají.
settings-performance-startup = Spuštění
settings-performance-account-switch = Přepnutí účtu
settings-performance-folder-switch = Přepnutí složky
settings-performance-thread-load = Načtení konverzace
settings-performance-push-refresh = Od push oznámení k obnovení
settings-performance-times = { $n ->
    [one] { $count }krát
    [few] { $count }krát
    [many] { $count }krát
   *[other] { $count }krát
}
settings-performance-slowest = { $count }, nejpomalejší { $max }
settings-performance-percentiles = p50 { $p50 } · p95 { $p95 }
settings-performance-none = Zatím žádné
settings-performance-under-ms = <1 ms
settings-performance-ms = { $ms } ms
settings-performance-seconds = { $s } s
settings-performance-cache = Úspěšnost mezipaměti
settings-performance-cache-detail = Na tomto zařízení nalezeno { $hits } z { $lookups } hledání
settings-performance-percent = { $percent } %
settings-performance-jmap = Požadavky JMAP
settings-performance-jmap-detail = HTTP { $http } · WebSocket { $websocket } · Stažení blobů { $blobs }
