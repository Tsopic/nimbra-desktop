## Settings › Data & Storage › Performance (src/performance.rs): read only, this run only.

settings-performance = Performance
settings-performance-detail = Times and counts since Nimbra opened. Kept in memory only, never saved or sent.
settings-performance-startup = Startup
settings-performance-account-switch = Account switch
settings-performance-folder-switch = Folder switch
settings-performance-thread-load = Conversation load
settings-performance-push-refresh = Push to refresh
settings-performance-times = { $n ->
    [one] { $count } time
   *[other] { $count } times
}
settings-performance-slowest = { $count }, slowest { $max }
settings-performance-percentiles = p50 { $p50 } · p95 { $p95 }
settings-performance-none = None yet
settings-performance-under-ms = <1 ms
settings-performance-ms = { $ms } ms
settings-performance-seconds = { $s } s
settings-performance-cache = Cache hit rate
settings-performance-cache-detail = { $hits } of { $lookups } lookups found on this device
settings-performance-percent = { $percent }%
settings-performance-jmap = JMAP requests
settings-performance-jmap-detail = HTTP { $http } · WebSocket { $websocket } · Blob downloads { $blobs }
