settings-performance = パフォーマンス
settings-performance-detail = Nimbraの起動後の処理時間と回数です。メモリ内にのみ保持され、保存や送信はされません。
settings-performance-startup = 起動
settings-performance-account-switch = アカウントの切り替え
settings-performance-folder-switch = フォルダーの切り替え
settings-performance-thread-load = 会話の読み込み
settings-performance-push-refresh = プッシュ通知から更新まで
settings-performance-times = { $n ->
   *[other] { $count }回
}
settings-performance-slowest = { $count }、最も遅い処理 { $max }
settings-performance-percentiles = p50 { $p50 } · p95 { $p95 }
settings-performance-none = まだありません
settings-performance-under-ms = <1 ms
settings-performance-ms = { $ms } ms
settings-performance-seconds = { $s } s
settings-performance-cache = キャッシュヒット率
settings-performance-cache-detail = { $lookups }回の検索中{ $hits }回、このデバイス上で見つかりました
settings-performance-percent = { $percent }%
settings-performance-jmap = JMAPリクエスト
settings-performance-jmap-detail = HTTP { $http } · WebSocket { $websocket } · Blobダウンロード { $blobs }
