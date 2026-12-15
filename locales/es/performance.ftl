settings-performance = Rendimiento
settings-performance-detail = Tiempos y recuentos desde que se abrió Nimbra. Solo se mantienen en memoria, nunca se guardan ni se envían.
settings-performance-startup = Inicio
settings-performance-account-switch = Cambio de cuenta
settings-performance-folder-switch = Cambio de carpeta
settings-performance-thread-load = Carga de conversación
settings-performance-push-refresh = De la notificación push a la actualización
settings-performance-times = { $n ->
    [one] { $count } vez
   *[other] { $count } veces
}
settings-performance-slowest = { $count }, más lento: { $max }
settings-performance-percentiles = p50 { $p50 } · p95 { $p95 }
settings-performance-none = Ninguno aún
settings-performance-under-ms = <1 ms
settings-performance-ms = { $ms } ms
settings-performance-seconds = { $s } s
settings-performance-cache = Tasa de aciertos de caché
settings-performance-cache-detail = { $hits } de { $lookups } consultas encontradas en este dispositivo
settings-performance-percent = { $percent }%
settings-performance-jmap = Solicitudes JMAP
settings-performance-jmap-detail = HTTP { $http } · WebSocket { $websocket } · Descargas de blobs { $blobs }
