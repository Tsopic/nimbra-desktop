settings-performance = Performances
settings-performance-detail = Durées et compteurs depuis l’ouverture de Nimbra. Conservés uniquement en mémoire, jamais enregistrés ni envoyés.
settings-performance-startup = Démarrage
settings-performance-account-switch = Changement de compte
settings-performance-folder-switch = Changement de dossier
settings-performance-thread-load = Chargement des conversations
settings-performance-push-refresh = Délai entre notification push et actualisation
settings-performance-times = { $n ->
    [one] { $count } fois
   *[other] { $count } fois
}
settings-performance-slowest = { $count }, au plus lent { $max }
settings-performance-percentiles = p50 { $p50 } · p95 { $p95 }
settings-performance-none = Aucun pour le moment
settings-performance-under-ms = <1 ms
settings-performance-ms = { $ms } ms
settings-performance-seconds = { $s } s
settings-performance-cache = Taux de succès du cache
settings-performance-cache-detail = { $hits } recherches sur { $lookups } ont abouti sur cet appareil
settings-performance-percent = { $percent } %
settings-performance-jmap = Requêtes JMAP
settings-performance-jmap-detail = HTTP { $http } · WebSocket { $websocket } · Téléchargements de blobs { $blobs }
