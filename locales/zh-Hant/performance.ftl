settings-performance = 效能
settings-performance-detail = 自 Nimbra 打開以來的耗時和次數。僅保留在記憶體中，不會儲存或傳送。
settings-performance-startup = 啟動
settings-performance-account-switch = 切換帳號
settings-performance-folder-switch = 切換資料夾
settings-performance-thread-load = 載入對話
settings-performance-push-refresh = 從收到推播到重新整理
settings-performance-times = { $n ->
   *[other] { $count } 次
}
settings-performance-slowest = { $count }，最慢 { $max }
settings-performance-percentiles = p50 { $p50 } · p95 { $p95 }
settings-performance-none = 暫無
settings-performance-under-ms = <1 毫秒
settings-performance-ms = { $ms } 毫秒
settings-performance-seconds = { $s } 秒
settings-performance-cache = 快取命中率
settings-performance-cache-detail = { $lookups } 次查詢中有 { $hits } 次在此裝置上找到
settings-performance-percent = { $percent }%
settings-performance-jmap = JMAP 要求
settings-performance-jmap-detail = HTTP { $http } · WebSocket { $websocket } · 下載資料區塊 { $blobs } 次
