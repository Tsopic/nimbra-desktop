settings-performance = 성능
settings-performance-detail = Nimbra 실행 후의 시간과 횟수입니다. 메모리에만 유지되며 저장되거나 전송되지 않습니다.
settings-performance-startup = 시작
settings-performance-account-switch = 계정 전환
settings-performance-folder-switch = 폴더 전환
settings-performance-thread-load = 대화 불러오기
settings-performance-push-refresh = 푸시 수신 후 새로 고침
settings-performance-times = { $n ->
   *[other] { $count }회
}
settings-performance-slowest = { $count }, 가장 느린 시간 { $max }
settings-performance-percentiles = p50 { $p50 } · p95 { $p95 }
settings-performance-none = 아직 없음
settings-performance-under-ms = <1 ms
settings-performance-ms = { $ms } ms
settings-performance-seconds = { $s } s
settings-performance-cache = 캐시 적중률
settings-performance-cache-detail = 조회 { $lookups }회 중 { $hits }회를 이 기기에서 찾음
settings-performance-percent = { $percent }%
settings-performance-jmap = JMAP 요청
settings-performance-jmap-detail = HTTP { $http } · WebSocket { $websocket } · Blob 다운로드 { $blobs }
