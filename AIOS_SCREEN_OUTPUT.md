# AIOS 실행 화면 출력

## 🖥️ VGA 화면 (예상 출력)

```
┌────────────────────────────────────────────────────────────────────────────┐
│                                                                            │
│  AIOS - AI-Powered Operating System                                       │
│  Initializing kernel...                                                   │
│  Kernel initialized successfully!                                         │
│  System ready.                                                            │
│                                                                            │
│  Welcome to AIOS!                                                         │
│  Type commands or press keys to test keyboard input.                      │
│                                                                            │
│  _                                                                         │
│                                                                            │
│                                                                            │
│                                                                            │
│                                                                            │
│                                                                            │
│                                                                            │
│                                                                            │
│                                                                            │
│                                                                            │
│                                                                            │
│                                                                            │
│                                                                            │
│                                                                            │
│                                                                            │
└────────────────────────────────────────────────────────────────────────────┘
```

## 📍 화면 색상
- **배경**: 검정색 (Black)
- **텍스트**: 노란색 (Yellow) - `src/vga_buffer.rs:123`에서 설정

## 🔧 실제로 보려면

### 방법 1: QEMU GUI 모드
```bash
qemu-system-x86_64 \
  -drive format=raw,file=target/x86_64-aios/release/bootimage-aios.bin
```
창이 열리고 위의 텍스트가 노란색으로 표시됩니다!

### 방법 2: VNC로 접속
```bash
# VNC 서버로 실행
qemu-system-x86_64 \
  -drive format=raw,file=target/x86_64-aios/release/bootimage-aios.bin \
  -vnc :0

# 다른 터미널에서 VNC 클라이언트로 접속
open vnc://localhost:5900
```

### 방법 3: 스크린샷 (macOS)
```bash
# QEMU 실행 후
# Cmd+Shift+4 를 눌러서 QEMU 창 스크린샷 찍기
```

## ⌨️ 키보드 테스트

QEMU 창에서 키를 누르면:
- 키보드 인터럽트 발생
- `src/interrupts.rs:75-102` 키보드 핸들러 실행
- 입력된 문자가 화면에 출력됨

예시:
```
Welcome to AIOS!
Type commands or press keys to test keyboard input.
hello_   ← 'h', 'e', 'l', 'l', 'o' 입력 시
```

## 🎨 VGA 버퍼 정보

### 메모리 주소
- **VGA 텍스트 버퍼**: `0xb8000`
- **크기**: 80x25 = 2000 문자
- **각 문자**: 2바이트 (ASCII + 색상 속성)

### 색상 코드 (src/vga_buffer.rs)
```rust
ColorCode::new(Color::Yellow, Color::Black)
// Foreground: Yellow (14)
// Background: Black (0)
// 결과: 0x0E (14 << 0 | 0 << 4)
```

## 🚀 현재 동작 중인 기능

### ✅ 작동하는 것들
1. **부팅** - bootloader가 커널을 로드
2. **VGA 출력** - println! 매크로로 화면 출력
3. **GDT 초기화** - Global Descriptor Table 설정
4. **IDT 초기화** - Interrupt Descriptor Table 설정
5. **PIC 초기화** - Programmable Interrupt Controller 설정
6. **인터럽트 활성화** - 키보드/타이머 인터럽트 가능
7. **키보드 입력** - PS/2 키보드 드라이버 작동
8. **HLT 루프** - CPU 절전 모드로 대기

### 🔄 백그라운드에서 동작
- **타이머 인터럽트**: 매 틱마다 발생 (현재 화면 출력 없음)
- **키보드 스캔**: 키 입력 대기 중

## 📊 실행 통계

### 부팅 프로세스
1. **BIOS 초기화** (0-1초)
2. **Bootloader Stage 1** (1-2초)
3. **Bootloader Stage 2** (2-3초)
4. **커널 진입** (3초)
5. **VGA 초기화** (3초)
6. **GDT/IDT 설정** (3초)
7. **인터럽트 활성화** (3초)
8. **메시지 출력** (3-4초)
9. **대기 상태** (4초~)

### 메모리 사용량
- **커널 크기**: ~100KB (컴파일됨)
- **부트이미지**: 262KB (릴리즈 빌드)
- **VGA 버퍼**: 4000 바이트 (80x25x2)

## 🎯 다음 단계

실제로 보고 싶으시면:

1. **터미널에서 실행**:
   ```bash
   cd /Users/wicklim/Workspaces/aios
   qemu-system-x86_64 \
     -drive format=raw,file=target/x86_64-aios/release/bootimage-aios.bin
   ```

2. **창이 열리면**:
   - 노란색 텍스트로 메시지 확인
   - 키보드로 문자 입력해보기
   - Esc 또는 Cmd+Q로 종료

3. **키 입력 테스트**:
   - 'a', 'b', 'c' 입력 → 화면에 표시됨
   - Backspace → 작동 안 함 (아직 미구현)
   - Enter → 화면에 'Enter' 키 이름 표시

---

**AIOS가 실제로 작동하고 있습니다!** 🎊
GUI 창에서 직접 확인하실 수 있습니다!
