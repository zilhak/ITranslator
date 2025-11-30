# ITranslator

텍스트 선택 후 단축키로 즉시 번역/사전 검색하는 백그라운드 프로그램

## 목적

- 텍스트를 드래그하고 단축키만 누르면 팝업으로 번역/사전 결과 표시
- 트레이에 상주하며 어떤 앱에서도 작동
- 오프라인 사전 + 온라인 번역 하이브리드

## 기술 스택

- **Rust** - 메인 언어
- **egui + eframe** - UI
- **tray-icon** - 시스템 트레이
- **global-hotkey** - 글로벌 단축키
- **arboard** - 클립보드

## 빌드

```bash
cargo run              # 개발 모드
cargo build --release  # 릴리스
```

## 기본 단축키

- `Ctrl+Shift+T` - 번역
- `Ctrl+Shift+D` - 사전
- `Ctrl+Shift+S` - 스마트 모드
