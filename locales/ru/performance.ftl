settings-performance = Производительность
settings-performance-detail = Время и счётчики с момента открытия Nimbra. Хранятся только в памяти, не сохраняются и не отправляются.
settings-performance-startup = Запуск
settings-performance-account-switch = Переключение аккаунта
settings-performance-folder-switch = Переключение папки
settings-performance-thread-load = Загрузка цепочки
settings-performance-push-refresh = От push-уведомления до обновления
settings-performance-times = { $n ->
    [one] { $count } раз
    [few] { $count } раза
    [many] { $count } раз
   *[other] { $count } раза
}
settings-performance-slowest = { $count }, дольше всего: { $max }
settings-performance-percentiles = p50 { $p50 } · p95 { $p95 }
settings-performance-none = Пока нет
settings-performance-under-ms = <1 мс
settings-performance-ms = { $ms } мс
settings-performance-seconds = { $s } с
settings-performance-cache = Доля попаданий в кэш
settings-performance-cache-detail = На этом устройстве найдены данные для { $hits } из { $lookups } запросов
settings-performance-percent = { $percent }%
settings-performance-jmap = Запросы JMAP
settings-performance-jmap-detail = HTTP { $http } · WebSocket { $websocket } · Загрузки объектов: { $blobs }
