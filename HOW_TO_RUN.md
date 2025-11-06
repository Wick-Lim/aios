# 🚀 AIOS 실행 가이드

## 빠른 시작

```bash
cd /Users/wicklim/Workspaces/aios

# GUI 창으로 실행 (권장)
qemu-system-x86_64 \
  -drive format=raw,file=target/x86_64-aios/release/bootimage-aios.bin
```

## 실행 후 화면

```
╔════════════════════════════════════════════════════════════════════════════╗
║                                                                            ║
║                       █████╗ ██╗ ██████╗ ███████╗                        ║
║                      ██╔══██╗██║██╔═══██╗██╔════╝                        ║
║                      ███████║██║██║   ██║███████╗                        ║
║                      ██╔══██║██║██║   ██║╚════██║                        ║
║                      ██║  ██║██║╚██████╔╝███████║                        ║
║                      ╚═╝  ╚═╝╚═╝ ╚═════╝ ╚══════╝                        ║
║                                                                            ║
║                   AI-Powered Operating System v0.1                        ║
║                                                                            ║
╚════════════════════════════════════════════════════════════════════════════╝

  [●] Booting kernel...
  [✓] GDT initialized
  [✓] IDT initialized
  [✓] PIC initialized
  [✓] Interrupts enabled

  System Ready!

  > Press any key to test keyboard input
  > Type to see keyboard echo on screen

  _
```

**색상**: 노란색 텍스트 on 검정 배경 🎨

## 실행 옵션

### 1. 기본 실행 (GUI 창)
```bash
qemu-system-x86_64 \
  -drive format=raw,file=target/x86_64-aios/release/bootimage-aios.bin
```
- ✅ 화면 출력 확인 가능
- ✅ 키보드 입력 테스트 가능
- ✅ 가장 직관적

### 2. 메모리 크기 지정
```bash
qemu-system-x86_64 \
  -drive format=raw,file=target/x86_64-aios/release/bootimage-aios.bin \
  -m 512M
```

### 3. 전체화면 모드
```bash
qemu-system-x86_64 \
  -drive format=raw,file=target/x86_64-aios/release/bootimage-aios.bin \
  -full-screen
```
- ESC 키로 전체화면 해제

### 4. 스크립트 사용
```bash
./run-aios.sh
```

## 키보드 테스트

QEMU 창에서 키를 누르면:
- 문자 키 (a-z, 0-9): 화면에 즉시 표시
- 특수 키 (Enter, Shift 등): 키 이름 표시
- Backspace: 아직 구현 안 됨

### 테스트 예시
```
> Press any key to test keyboard input
> Type to see keyboard echo on screen

hello world_   ← 입력한 내용
```

## 종료 방법

### macOS
- `Cmd + Q`: QEMU 종료
- 창 닫기 버튼 클릭

### Linux
- `Ctrl + Alt + Q`: QEMU 종료
- 창 닫기

## 깜빡임 최소화

### 부팅 과정 (총 2-3초)
1. **0-1초**: BIOS 메시지 (어두움)
2. **1-2초**: 부트로더 (깜빡임)
3. **2초+**: **AIOS 화면 안정화** ✨

깜빡임은 부팅 과정의 자연스러운 현상입니다.
2-3초 후 노란색 AIOS 화면이 안정적으로 나타납니다!

## 문제 해결

### QEMU 창이 안 열려요
```bash
# QEMU가 설치되었는지 확인
which qemu-system-x86_64

# 설치 안 되어 있으면 (macOS)
brew install qemu
```

### 화면이 검게 나와요
- 2-3초 기다려주세요 (부팅 중)
- 여전히 검은색이면 Ctrl+C로 종료 후 재실행

### 키보드가 작동 안 해요
- QEMU 창이 활성화되어 있는지 확인
- 창을 클릭해서 포커스 주기

## 고급 옵션

### 디버그 모드
```bash
qemu-system-x86_64 \
  -drive format=raw,file=target/x86_64-aios/release/bootimage-aios.bin \
  -serial stdio \
  -d int
```

### GDB 디버깅
```bash
# 터미널 1: QEMU with GDB server
qemu-system-x86_64 \
  -drive format=raw,file=target/x86_64-aios/release/bootimage-aios.bin \
  -s -S

# 터미널 2: GDB 연결
gdb target/x86_64-aios/release/aios
(gdb) target remote :1234
(gdb) continue
```

## 즐기세요! 🎉

AIOS에 오신 것을 환영합니다!
- 키보드로 입력해보세요
- 화면에 즉시 표시됩니다
- AI 기반 OS의 첫 걸음입니다!

---

**파일 위치**: `/Users/wicklim/Workspaces/aios/target/x86_64-aios/release/bootimage-aios.bin`
**크기**: 262KB
**타겟**: x86_64 bare-metal
