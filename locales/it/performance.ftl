settings-performance = Prestazioni
settings-performance-detail = Tempi e conteggi dall’apertura di Nimbra. Conservati solo in memoria, mai salvati o inviati.
settings-performance-startup = Avvio
settings-performance-account-switch = Cambio account
settings-performance-folder-switch = Cambio cartella
settings-performance-thread-load = Caricamento conversazione
settings-performance-push-refresh = Dalla notifica push all’aggiornamento
settings-performance-times = { $n ->
    [one] { $count } volta
   *[other] { $count } volte
}
settings-performance-slowest = { $count }, più lento { $max }
settings-performance-percentiles = p50 { $p50 } · p95 { $p95 }
settings-performance-none = Ancora nessuno
settings-performance-under-ms = <1 ms
settings-performance-ms = { $ms } ms
settings-performance-seconds = { $s } s
settings-performance-cache = Percentuale di riscontri nella cache
settings-performance-cache-detail = { $hits } ricerche su { $lookups } hanno trovato dati su questo dispositivo
settings-performance-percent = { $percent }%
settings-performance-jmap = Richieste JMAP
settings-performance-jmap-detail = HTTP { $http } · WebSocket { $websocket } · Download di blob { $blobs }
