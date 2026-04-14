# ISMS-P 인증기준 점검 도구

KISA ISMS-P(정보보호 및 개인정보보호 관리체계) 인증기준 102개 통제항목에 대한 자체점검 웹 도구입니다.
Rust(Axum) 백엔드 + Vanilla JS 프론트엔드로 구성되며, 단일 바이너리로 배포 가능합니다.

## 주요 기능

- 3개 도메인, 102개 통제항목 점검 (선택적 도메인 점검 지원)
  - 관리체계 수립 및 운영 (16개)
  - 보호대책 요구사항 (64개)
  - 개인정보 처리 단계별 요구사항 (22개)
- 실시간 진행률 및 준수율 표시
- 비준수 항목 갭 분석 및 우선순위별 개선 권고
- 마크다운 형식 점검 보고서 자동 생성 및 다운로드
- 정적 파일을 바이너리에 임베딩 (`rust-embed`) → 단일 실행파일 배포

## 기술 스택

| 구분 | 기술 |
|------|------|
| 백엔드 | Rust, Axum 0.7, Tokio |
| 프론트엔드 | Vanilla JS, HTML, CSS |
| 직렬화 | serde, serde_json |
| 정적 파일 임베딩 | rust-embed |
| 날짜 처리 | chrono |

## 프로젝트 구조

```
isms-checker/
├── Cargo.toml
├── src/
│   ├── main.rs        # Axum 웹서버 및 라우팅
│   ├── controls.rs    # ISMS-P 102개 통제항목 정의
│   ├── models.rs      # 요청/응답 데이터 모델
│   └── report.rs      # 마크다운 보고서 생성
└── static/
    ├── index.html     # SPA 진입점
    ├── app.js         # 점검 UI 로직
    └── style.css      # 스타일
```

## 실행 방법

```bash
# 개발 모드
cargo run

# 릴리스 빌드 (strip + LTO 적용)
cargo build --release
./target/release/isms-checker
```

서버가 `http://localhost:8080` 에서 실행됩니다.

## API

| 메서드 | 경로 | 설명 |
|--------|------|------|
| GET | `/` | 점검 웹 UI |
| GET | `/api/controls` | 전체 통제항목 목록 (JSON) |
| POST | `/api/check` | 점검 결과 제출 → 마크다운 보고서 반환 |

### POST `/api/check` 요청 예시

```json
{
  "org_name": "OOO 주식회사",
  "scope": "전사 정보시스템",
  "results": [
    { "id": "1.1.1", "status": "compliant" },
    { "id": "1.1.2", "status": "non-compliant" },
    { "id": "1.1.3", "status": "na" }
  ]
}
```

## 참고

- [KISA ISMS-P 인증](https://isms.kisa.or.kr)
