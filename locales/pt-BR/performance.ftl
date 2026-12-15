settings-performance = Desempenho
settings-performance-detail = Tempos e contagens desde que o Nimbra foi aberto. Mantidos apenas na memória, nunca salvos nem enviados.
settings-performance-startup = Inicialização
settings-performance-account-switch = Troca de conta
settings-performance-folder-switch = Troca de pasta
settings-performance-thread-load = Carregamento de conversa
settings-performance-push-refresh = Da notificação push à atualização
settings-performance-times = { $n ->
    [one] { $count } vez
   *[other] { $count } vezes
}
settings-performance-slowest = { $count }, mais lento: { $max }
settings-performance-percentiles = p50 { $p50 } · p95 { $p95 }
settings-performance-none = Nenhum ainda
settings-performance-under-ms = <1 ms
settings-performance-ms = { $ms } ms
settings-performance-seconds = { $s } s
settings-performance-cache = Taxa de acertos do cache
settings-performance-cache-detail = { $hits } de { $lookups } consultas encontradas neste dispositivo
settings-performance-percent = { $percent }%
settings-performance-jmap = Solicitações JMAP
settings-performance-jmap-detail = HTTP { $http } · WebSocket { $websocket } · Downloads de blobs { $blobs }
