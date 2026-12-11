# pkg/

## Core

| Package | Description | Key API |
|---|---|---|
| `toulmin` | Core engine. Defeats graph + h-Categoriser verdict | `NewGraph`, `Evaluate`, `RunCases` |

## 표준 함수 패키지 (tanglstd)

판정 패키지(`policy`, `state`, `approve`, `price`, `feature`, `moderate`, `expression`)와 런타임 패키지(`auth`, `authz`, `cache`, `client`, `config`, `crypto`, `errors`, `file`, `image`, `mail`, `pagination`, `pgtypex`, `queue`, `redact`, `response`, `session`, `storage`, `text`)는 별도 저장소 [tanglstd](https://github.com/park-jun-woo/tanglstd)로 옮겼다. import 경로는 `github.com/park-jun-woo/tanglstd/<패키지>`다. rule·do 함수 규격과 패키지 표도 tanglstd `README.md`에 있다.
