settings-performance = Desempenho
settings-performance-detail = Tempos e contagens desde que o Nimbra foi aberto. Mantidos apenas na memória, nunca guardados nem enviados.
settings-performance-startup = Arranque
settings-performance-account-switch = Mudança de conta
settings-performance-folder-switch = Mudança de pasta
settings-performance-thread-load = Carregamento de conversa
settings-performance-push-refresh = Da notificação push à atualização
settings-performance-times = { $n ->
    [one] { $count } vez
   *[other] { $count } vezes
}
settings-performance-slowest = { $count }, mais lento: { $max }
settings-performance-percentiles = p50 { $p50 } · p95 { $p95 }
settings-performance-none = Ainda nenhum
settings-performance-under-ms = <1 ms
settings-performance-ms = { $ms } ms
settings-performance-seconds = { $s } s
settings-performance-cache = Taxa de acertos da cache
settings-performance-cache-detail = { $hits } de { $lookups } consultas encontradas neste dispositivo
settings-performance-percent = { $percent }%
settings-performance-jmap = Pedidos JMAP
settings-performance-jmap-detail = HTTP { $http } · WebSocket { $websocket } · Transferências de blobs { $blobs }
