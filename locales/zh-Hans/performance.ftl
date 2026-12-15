settings-performance = 性能
settings-performance-detail = 自 Nimbra 打开以来的耗时和次数。仅保留在内存中，不会保存或发送。
settings-performance-startup = 启动
settings-performance-account-switch = 切换账户
settings-performance-folder-switch = 切换文件夹
settings-performance-thread-load = 载入对话
settings-performance-push-refresh = 从收到推送到刷新
settings-performance-times = { $n ->
   *[other] { $count } 次
}
settings-performance-slowest = { $count }，最慢 { $max }
settings-performance-percentiles = p50 { $p50 } · p95 { $p95 }
settings-performance-none = 暂无
settings-performance-under-ms = <1 毫秒
settings-performance-ms = { $ms } 毫秒
settings-performance-seconds = { $s } 秒
settings-performance-cache = 缓存命中率
settings-performance-cache-detail = { $lookups } 次查找中有 { $hits } 次在此设备上找到
settings-performance-percent = { $percent }%
settings-performance-jmap = JMAP 请求
settings-performance-jmap-detail = HTTP { $http } · WebSocket { $websocket } · 下载数据块 { $blobs } 次
