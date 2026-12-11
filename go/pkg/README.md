# pkg/

## Core

| Package | Description | Key API |
|---|---|---|
| `toulmin` | Core engine. Defeats graph + h-Categoriser verdict | `NewGraph`, `Evaluate`, `RunCases` |

## 표준 함수 패키지 (tangostd)

판정 패키지(`policy`, `state`, `approve`, `price`, `feature`, `moderate`, `expression`)와 런타임 패키지(`auth`, `authz`, `cache`, `client`, `config`, `crypto`, `errors`, `file`, `image`, `mail`, `pagination`, `pgtypex`, `queue`, `redact`, `response`, `session`, `storage`, `text`)는 별도 저장소 [tangostd](https://github.com/toulminhq/tangostd)로 옮겼다. import 경로는 `github.com/toulminhq/tangostd/<패키지>`다. rule·do 함수 규격과 패키지 표도 tangostd `README.md`에 있다.
