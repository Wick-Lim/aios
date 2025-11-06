# AIOS 테스트 가이드
# @test-engineer

## 테스트 전략

### 1. 단위 테스트 (Unit Tests)

개별 함수 및 모듈 테스트

#### 실행 방법
```bash
cargo test --lib
```

#### 예시
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test_case]
    fn test_heap_allocation() {
        use alloc::boxed::Box;
        let heap_value = Box::new(42);
        assert_eq!(*heap_value, 42);
    }
}
```

### 2. 통합 테스트 (Integration Tests)

QEMU에서 실행되는 전체 시스템 테스트

#### 실행 방법
```bash
cargo test
```

#### QEMU 설정
- 시리얼 포트로 테스트 출력
- 특수 종료 코드로 성공/실패 판단
- 타임아웃: 300초

### 3. 성능 테스트

#### 벤치마크
```bash
# 스케줄러 성능 측정
cargo bench --bench scheduler_bench

# 메모리 할당 성능
cargo bench --bench allocator_bench
```

### 4. AI 모델 테스트

#### 추론 정확도 테스트
```rust
#[test_case]
fn test_ai_inference_accuracy() {
    let engine = InferenceEngine::new();
    engine.init().expect("Failed to initialize");

    let input = Tensor::from_array(&[1.0, 2.0, 3.0], &[1, 3]);
    let output = engine.infer(&input).expect("Inference failed");

    // 예상 결과와 비교
    assert!(output.data[0] > 0.9);
}
```

#### AI 보안 테스트
```rust
#[test_case]
fn test_anomaly_detection() {
    let detector = AnomalyDetector::new();

    // 정상 패턴
    let normal = [1, 2, 3, 4, 5];
    assert_eq!(detector.detect_syscall_anomaly(&normal), false);

    // 비정상 패턴
    let anomalous = [1, 1, 1, 1, 100];
    assert_eq!(detector.detect_syscall_anomaly(&anomalous), true);
}
```

## QEMU 테스트 환경

### 기본 설정
```bash
qemu-system-x86_64 \
    -drive format=raw,file=target/x86_64-aios/debug/bootimage-aios.bin \
    -device isa-debug-exit,iobase=0xf4,iosize=0x04 \
    -serial stdio \
    -display none
```

### 디버깅 모드
```bash
qemu-system-x86_64 \
    -drive format=raw,file=target/x86_64-aios/debug/bootimage-aios.bin \
    -s -S \
    -serial mon:stdio
```

GDB 연결:
```bash
gdb target/x86_64-aios/debug/aios
(gdb) target remote :1234
(gdb) continue
```

## CI/CD 파이프라인

### GitHub Actions

워크플로우는 자동으로:
1. 코드 체크 (`cargo check`)
2. 테스트 실행 (`cargo test`)
3. 포맷 확인 (`cargo fmt`)
4. Clippy 린팅 (`cargo clippy`)

### 로컬 실행
```bash
# 모든 체크 실행
./scripts/check-all.sh
```

## 테스트 커버리지

### 커버리지 측정
```bash
cargo install cargo-tarpaulin
cargo tarpaulin --out Html
```

### 목표
- 단위 테스트: 80% 이상
- 통합 테스트: 주요 기능 100%
- AI 모듈: 90% 이상

## 테스트 작성 가이드라인

### 1. 테스트 이름
```rust
// Good: 명확하고 구체적
#[test_case]
fn test_page_allocator_returns_unique_frames() { }

// Bad: 모호함
#[test_case]
fn test1() { }
```

### 2. Arrange-Act-Assert 패턴
```rust
#[test_case]
fn test_process_creation() {
    // Arrange
    let scheduler = Scheduler::new();
    let pcb = ProcessControlBlock::new(1);

    // Act
    scheduler.add_process(pcb);

    // Assert
    assert_eq!(scheduler.process_count(), 1);
}
```

### 3. 에지 케이스 테스트
```rust
#[test_case]
fn test_allocator_on_empty_heap() {
    // 힙이 비었을 때
}

#[test_case]
fn test_allocator_on_full_heap() {
    // 힙이 가득 찼을 때
}

#[test_case]
fn test_allocator_with_zero_size() {
    // 크기가 0인 할당
}
```

## 스트레스 테스트

### 메모리 스트레스 테스트
```rust
#[test_case]
fn stress_test_memory_allocation() {
    for _ in 0..1000 {
        let v = Box::new([0u8; 1024]);
        // 사용 후 자동 해제
    }
}
```

### 스케줄러 스트레스 테스트
```rust
#[test_case]
fn stress_test_scheduler() {
    let mut scheduler = Scheduler::new();
    for i in 0..256 {
        scheduler.add_task(i, 0);
    }
    // 모든 태스크가 실행되는지 확인
}
```

## 회귀 테스트

모든 버그 수정에는 회귀 테스트 추가:

```rust
// Issue #42: Heap allocator panic on large allocation
#[test_case]
fn test_issue_42_large_allocation() {
    let large = Box::new([0u8; 10000]);
    assert_eq!(large.len(), 10000);
}
```

## 테스트 격리

각 테스트는 독립적으로 실행 가능해야 함:
- 전역 상태 의존성 최소화
- 테스트 간 순서 의존성 제거
- 각 테스트 후 정리 (cleanup)

## 모의 객체 (Mocking)

하드웨어 의존성 모킹:

```rust
pub trait StorageDevice {
    fn read(&self, sector: u64) -> [u8; 512];
}

struct MockStorage {
    data: [[u8; 512]; 100],
}

impl StorageDevice for MockStorage {
    fn read(&self, sector: u64) -> [u8; 512] {
        self.data[sector as usize]
    }
}

#[test_case]
fn test_filesystem_with_mock() {
    let storage = MockStorage::new();
    let fs = FileSystem::new(storage);
    // 실제 하드웨어 없이 테스트
}
```

## 퍼징 (Fuzzing)

### cargo-fuzz 사용
```bash
cargo install cargo-fuzz
cargo fuzz run fuzz_syscall
```

### 퍼징 타겟
```rust
#[export_name = "rust_fuzzer_test_input"]
pub fn fuzz_syscall(data: &[u8]) {
    if data.len() >= 8 {
        let syscall_num = u64::from_le_bytes(data[0..8].try_into().unwrap());
        let _ = handle_syscall(syscall_num, &[]);
    }
}
```

## 지속적 테스트

개발 중 자동 테스트 실행:

```bash
cargo install cargo-watch
cargo watch -x test
```
