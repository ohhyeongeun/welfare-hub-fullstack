[한국어](README.md) | [English](README.en.md) | [简体中文](README.zh.md)

# welfare-hub-fullstack (사회적기업·공익 실무 통합 허브)

Rust(`axum`, `sqlx`) 백엔드와 HTML/JS(`vite`) 프런트엔드, Google Apps Script 연동 코드를 통합한 오픈소스 풀스택 웹 애플리케이션입니다.

## 주요 기능

- **예비사회적기업 지정·SVI 자가진단**: 지정 요건 점검, SVI 지표 시뮬레이션, 사업계획서 초안 지원
- **영수증 경비 적격성 검증 및 증빙 패키징**: 규칙 기반 검증 및 선택적 Gemini API 연동(`GEMINI_API_KEY`)
- **지원사업 공고·정책자금 조회**: 공공데이터포털 API(`DATA_GO_KR_API_KEY`) 연동 및 미설정 시 내장 JSON 폴백
- **지역 돌봄 수요 공간 분석 및 창업팀 워크스페이스**: SQLite/PostgreSQL 기반 팀·후원·봉사 데이터 관리
- **Google 스프레드시트 연동 (`apps_script/Code.gs`)**: Apps Script 웹 앱으로 진단·검증 기록 자동 적재

## 프로젝트 구조

```text
.
├── Cargo.toml                 # Rust 백엔드 의존성 및 패키지 설정
├── src/
│   ├── main.rs                # Axum API 서버 및 라우터 (로컬 git 푸시 필요 시 Drive 원본 참고)
│   └── db.rs                  # SQLite / PostgreSQL 연동 계층
├── migrations/
│   └── 001_init.sql           # 초기 데이터베이스 스키마
├── index.html                 # 프런트엔드 웹 UI (로컬 git 푸시 필요 시 Drive 원본 참고)
├── package.json               # Vite 개발/빌드 설정
├── vite.config.ts             # /api 프록시 설정
├── data/                      # 내장 공고·지표 참조 데이터
├── apps_script/
│   └── Code.gs                # Google Sheets 연동 스크립트 (SPREADSHEET_ID 설정 필요)
├── .env.example               # 환경 변수 템플릿
├── LICENSE                    # Apache License 2.0
└── NOTICE                     # 저작권 고지
```

## 시작하기

### 1. 환경 변수 설정

`.env.example`을 복사해 `.env` 파일을 생성하고 본인의 API 키 및 설정값을 입력합니다. (`.env`는 `.gitignore`에 포함되어 저장소에 커밋되지 않습니다.)

```bash
cp .env.example .env
```

주요 환경 변수:
- `DATA_GO_KR_API_KEY`: 공공데이터포털 일반 인증키 (미설정 시 내장 공고 데이터로 폴백)
- `GEMINI_API_KEY`: (선택) Gemini API 키 (미설정 시 규칙 기반 분석 사용)
- `ADMIN_EMAILS`: 관리자 계정 이메일 목록 (쉼표 구분, 예: `admin@example.com`)
- `DATABASE_URL`: 기본값 `sqlite://data/social_hub.db?mode=rwc` (PostgreSQL 전환 가능)
- `HOST` / `PORT`: 기본값 `127.0.0.1` / `3000`

### 2. 백엔드 + 웹 UI 실행

```bash
cargo run
```

실행 후 브라우저에서 `http://127.0.0.1:3000`으로 접속합니다.

### 3. 프런트엔드 개발 서버 실행 (선택)

```bash
npm install
npm run dev
```

`vite.config.ts`가 `/api` 요청을 `http://127.0.0.1:3000`으로 프록시합니다.

### 4. Google Apps Script 연동 (선택)

1. Google 스프레드시트를 생성하고 **확장 프로그램 > Apps Script**에 `apps_script/Code.gs`를 붙여넣습니다.
2. **프로젝트 설정 > 스크립트 속성**에 `SPREADSHEET_ID`를 등록하거나 코드 내 `YOUR_SPREADSHEET_ID_HERE`를 본인의 스프레드시트 ID로 교체합니다.
3. 웹 앱으로 배포한 URL을 프런트엔드 설정 화면에 입력해 연동합니다.

## 라이선스

이 프로젝트는 **Apache License 2.0**을 따릅니다. 자세한 내용은 [LICENSE](LICENSE) 및 [NOTICE](NOTICE) 파일을 참고하세요.
