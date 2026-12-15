settings-performance = Απόδοση
settings-performance-detail = Χρόνοι και μετρήσεις από το άνοιγμα του Nimbra. Παραμένουν μόνο στη μνήμη και δεν αποθηκεύονται ούτε αποστέλλονται.
settings-performance-startup = Εκκίνηση
settings-performance-account-switch = Εναλλαγή λογαριασμού
settings-performance-folder-switch = Εναλλαγή φακέλου
settings-performance-thread-load = Φόρτωση συζήτησης
settings-performance-push-refresh = Από την ειδοποίηση ώθησης έως την ανανέωση
settings-performance-times = { $n ->
    [one] { $count } φορά
   *[other] { $count } φορές
}
settings-performance-slowest = { $count }, πιο αργή: { $max }
settings-performance-percentiles = p50 { $p50 } · p95 { $p95 }
settings-performance-none = Καμία μέτρηση ακόμη
settings-performance-under-ms = <1 ms
settings-performance-ms = { $ms } ms
settings-performance-seconds = { $s } δευτ.
settings-performance-cache = Ποσοστό επιτυχίας κρυφής μνήμης
settings-performance-cache-detail = Σε { $hits } από { $lookups } αναζητήσεις το αποτέλεσμα βρέθηκε στη συσκευή
settings-performance-percent = { $percent }%
settings-performance-jmap = Αιτήματα JMAP
settings-performance-jmap-detail = HTTP { $http } · WebSocket { $websocket } · Λήψεις δυαδικών δεδομένων { $blobs }
