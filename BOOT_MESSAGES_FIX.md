# AIOS 부팅 메시지 깜빡임 해결 가이드

## 🔍 문제 상황

QEMU에서 AIOS 실행 시 다음 메시지들이 깜빡거림:
```
SeaBIOS (version rel-1.16.2...)
iPXE (http://ipxe.org) 00:03.0 CA00...
Booting from Hard Disk...
Booting (first stage)...
Booting (second stage)...
```

## 💡 원인

1. **SeaBIOS**: QEMU의 기본 BIOS - 하드웨어 초기화
2. **iPXE**: 네트워크 부팅 옵션 (우리는 사용 안 함)
3. **화면 클리어**: 각 단계마다 화면을 지움 (`[2J` ANSI 코드)
4. **부트로더**: bootloader crate가 2단계로 부팅

## ✅ 해결 방법

### 방법 1: 그냥 기다리기 (권장)
**부팅이 매우 빠릅니다 (2-3초)!**

```bash
./run-aios.sh
```

- BIOS 메시지: 1초
- 부트로더: 1초
- **AIOS 커널**: 1초 후 화면에 표시! ✨

깜빡임은 정상이며, 곧 안정적인 AIOS 화면이 나타납니다.

### 방법 2: iPXE 비활성화
QEMU를 다시 컴파일해서 iPXE 제거 (복잡함, 비권장)

### 방법 3: 직접 커널 부팅 (실험적)
bootloader 없이 직접 부팅:
```bash
qemu-system-x86_64 -kernel target/x86_64-aios/release/aios
```
⚠️ 주의: 현재는 bootloader가 필요함

### 방법 4: 화면 출력 속도 개선

커널에서 즉시 화면을 채워서 깜빡임 감소:

**수정할 파일**: `src/main.rs`

```rust
#[no_mangle]
pub extern "C" fn _start() -> ! {
    // 화면을 빠르게 채워서 깜빡임 최소화
    for _ in 0..24 {
        println!("");  // 빈 줄로 화면 채우기
    }

    // 메시지 출력
    println!("╔════════════════════════════════════════════╗");
    println!("║  AIOS - AI-Powered Operating System       ║");
    println!("╚════════════════════════════════════════════╝");

    // ... 나머지 코드
}
```

## 🎨 깜빡임을 더 줄이는 방법

### 옵션 1: 부팅 스플래시 구현
```rust
// 부팅 시 큰 ASCII 아트 표시
const SPLASH: &str = r#"
    ___    ____  ____  _____
   /   |  /  _/ / __ \/ ___/
  / /| |  / /  / / / /\__ \
 / ___ |_/ /  / /_/ /___/ /
/_/  |_/___/  \____//____/

AI-Powered Operating System
"#;

println!("{}", SPLASH);
```

### 옵션 2: 전체 화면 모드
```bash
# 전체 화면으로 실행 (깜빡임이 덜 보임)
qemu-system-x86_64 \
  -drive format=raw,file=target/x86_64-aios/release/bootimage-aios.bin \
  -full-screen
```

### 옵션 3: 부팅 로고 추가
```rust
// VGA 텍스트 아트로 화면 가득 채우기
pub fn show_boot_logo() {
    for _ in 0..25 {  // 전체 화면 채우기
        println!("                                                                                ");
    }

    // 로고 출력 (중앙)
    let logo = r#"
        ╔═══════════════════════════════════════╗
        ║                                       ║
        ║     █████╗ ██╗ ██████╗ ███████╗     ║
        ║    ██╔══██╗██║██╔═══██╗██╔════╝     ║
        ║    ███████║██║██║   ██║███████╗     ║
        ║    ██╔══██║██║██║   ██║╚════██║     ║
        ║    ██║  ██║██║╚██████╔╝███████║     ║
        ║    ╚═╝  ╚═╝╚═╝ ╚═════╝ ╚══════╝     ║
        ║                                       ║
        ║   AI-Powered Operating System v0.1   ║
        ║                                       ║
        ╚═══════════════════════════════════════╝
    "#;

    println!("{}", logo);
}
```

## 🚀 최적화된 실행 스크립트

**`run-aios.sh`** 사용:
```bash
#!/bin/bash
# 최적화된 AIOS 실행

# 빠른 부팅을 위한 메모리 설정
qemu-system-x86_64 \
  -drive format=raw,file=target/x86_64-aios/release/bootimage-aios.bin \
  -m 128M \
  -no-reboot
```

## 📊 부팅 타임라인

```
시간     이벤트                    화면
────────────────────────────────────────
0.0s     QEMU 시작               [검은 화면]
0.2s     SeaBIOS 로드            "SeaBIOS..."
0.5s     iPXE 초기화             "iPXE..." (깜빡)
1.0s     부트로더 1단계          "Booting (first stage)..."
1.5s     부트로더 2단계          "Booting (second stage)..."
2.0s     커널 진입               [화면 클리어]
2.1s     VGA 초기화
2.2s     AIOS 메시지 출력        "AIOS - AI-Powered..." ✨
────────────────────────────────────────
2.5s+    안정적 화면             [깜빡임 없음]
```

## 💡 결론

**깜빡임은 정상입니다!**

- 총 부팅 시간: ~2-3초
- 깜빡임 기간: ~2초
- **AIOS 안정 화면**: 2초 후

그냥 `./run-aios.sh`를 실행하고 2-3초만 기다리면
**노란색 AIOS 화면**이 안정적으로 나타납니다! 🎉

---

## 🎮 실행 방법

```bash
cd /Users/wicklim/Workspaces/aios

# 방법 1: 스크립트 사용 (권장)
./run-aios.sh

# 방법 2: 직접 실행
qemu-system-x86_64 \
  -drive format=raw,file=target/x86_64-aios/release/bootimage-aios.bin

# 방법 3: 전체화면
qemu-system-x86_64 \
  -drive format=raw,file=target/x86_64-aios/release/bootimage-aios.bin \
  -full-screen
```

**2-3초만 기다리세요!** 그러면 깜빡임이 멈추고 AIOS가 나타납니다! ✨
