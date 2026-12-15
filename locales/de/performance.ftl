settings-performance = Leistung
settings-performance-detail = Zeiten und Anzahlen seit dem Öffnen von Nimbra. Nur im Arbeitsspeicher, nie gespeichert oder gesendet.
settings-performance-startup = Start
settings-performance-account-switch = Kontowechsel
settings-performance-folder-switch = Ordnerwechsel
settings-performance-thread-load = Unterhaltung laden
settings-performance-push-refresh = Von Push bis Aktualisierung
settings-performance-times = { $n ->
    [one] { $count } Mal
   *[other] { $count } Mal
}
settings-performance-slowest = { $count }, langsamster Wert { $max }
settings-performance-percentiles = p50 { $p50 } · p95 { $p95 }
settings-performance-none = Noch keine
settings-performance-under-ms = <1 ms
settings-performance-ms = { $ms } ms
settings-performance-seconds = { $s } s
settings-performance-cache = Cache-Trefferquote
settings-performance-cache-detail = { $hits } von { $lookups } Abfragen wurden auf diesem Gerät gefunden
settings-performance-percent = { $percent }%
settings-performance-jmap = JMAP-Anfragen
settings-performance-jmap-detail = HTTP { $http } · WebSocket { $websocket } · Blob-Downloads { $blobs }
