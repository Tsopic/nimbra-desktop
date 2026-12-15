settings-performance = Продуктивність
settings-performance-detail = Час і лічильники від відкриття Nimbra. Зберігаються лише в пам’яті, не записуються на диск і не надсилаються.
settings-performance-startup = Запуск
settings-performance-account-switch = Перемикання облікового запису
settings-performance-folder-switch = Перемикання папки
settings-performance-thread-load = Завантаження розмови
settings-performance-push-refresh = Від push-сповіщення до оновлення
settings-performance-times = { $n ->
    [one] { $count } раз
    [few] { $count } рази
    [many] { $count } разів
   *[other] { $count } раза
}
settings-performance-slowest = { $count }, найдовше: { $max }
settings-performance-percentiles = p50 { $p50 } · p95 { $p95 }
settings-performance-none = Ще немає
settings-performance-under-ms = <1 мс
settings-performance-ms = { $ms } мс
settings-performance-seconds = { $s } с
settings-performance-cache = Частка влучань у кеш
settings-performance-cache-detail = На цьому пристрої знайдено дані для { $hits } із { $lookups } запитів
settings-performance-percent = { $percent }%
settings-performance-jmap = Запити JMAP
settings-performance-jmap-detail = HTTP { $http } · WebSocket { $websocket } · Завантаження об’єктів: { $blobs }
