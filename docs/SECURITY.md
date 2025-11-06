# AIOS 보안 가이드라인
# @security-agent

## 보안 코딩 원칙

### 1. Unsafe 코드 사용 규칙

#### 필수 요구사항
- 모든 `unsafe` 블록에는 상세한 주석 필수
- Safety invariants를 명확히 문서화
- 가능한 경우 safe abstraction으로 래핑

#### 예시
```rust
// GOOD
/// # Safety
/// This function is unsafe because it dereferences a raw pointer.
/// Caller must ensure:
/// - ptr is valid and properly aligned
/// - ptr points to initialized memory
/// - no other references to this memory exist
unsafe fn read_ptr(ptr: *const u8) -> u8 {
    *ptr
}

// BAD
unsafe fn read_ptr(ptr: *const u8) -> u8 {
    *ptr // No safety documentation!
}
```

### 2. 메모리 안전성

#### 체크리스트
- [ ] 버퍼 오버플로우 검사
- [ ] 정수 오버플로우 처리
- [ ] Null 포인터 역참조 방지
- [ ] Use-after-free 방지
- [ ] Double-free 방지

#### 금지 사항
```rust
// 금지: 검증되지 않은 인덱스 접근
let value = buffer[user_input]; // ❌

// 권장: 경계 검사
let value = buffer.get(user_input).ok_or("Index out of bounds")?; // ✅
```

### 3. 입력 검증

모든 외부 입력은 검증 필수:
- 시스템 콜 매개변수
- 사용자 입력
- 하드웨어로부터의 데이터
- 네트워크 데이터

```rust
pub fn handle_syscall(syscall_num: u64, args: &[u64]) -> Result<u64, Error> {
    // 1. 범위 검증
    if syscall_num > MAX_SYSCALL {
        return Err(Error::InvalidSyscall);
    }

    // 2. 매개변수 검증
    validate_args(syscall_num, args)?;

    // 3. 권한 검증
    check_permissions(current_process(), syscall_num)?;

    // 4. 실행
    execute_syscall(syscall_num, args)
}
```

### 4. 권한 관리

#### 최소 권한 원칙
- 프로세스는 필요한 최소한의 권한만 보유
- 권한 상승은 명시적으로만 허용
- 모든 권한 변경은 감사 로그 기록

#### 구현
```rust
pub fn check_file_access(uid: u32, file: &File, mode: AccessMode) -> bool {
    // 소유자 확인
    if file.owner_uid == uid {
        return (file.owner_perms & mode) != 0;
    }

    // 그룹 확인
    if is_in_group(uid, file.group_gid) {
        return (file.group_perms & mode) != 0;
    }

    // 기타 사용자 권한
    (file.other_perms & mode) != 0
}
```

### 5. AI 모델 보안

#### 모델 무결성
- 모델 로드 시 서명 검증
- 모델 변조 탐지
- 안전한 모델 업데이트 메커니즘

```rust
pub fn load_model(data: &[u8], signature: &[u8]) -> Result<Model, Error> {
    // 1. 서명 검증
    verify_signature(data, signature)?;

    // 2. 모델 포맷 검증
    validate_model_format(data)?;

    // 3. 안전한 파싱
    parse_model(data)
}
```

#### 추론 결과 검증
- AI 출력의 범위 검증
- 악의적 입력 필터링
- Adversarial attack 방어

### 6. 감사 로깅

중요 보안 이벤트 로깅:
- 권한 변경
- 파일 접근 (특히 실패)
- 네트워크 연결
- AI 모델 로드/실행
- 이상 행위 탐지

```rust
pub fn log_security_event(event: SecurityEvent) {
    let timestamp = get_timestamp();
    let process = current_process();

    write_audit_log(&format!(
        "[{}] PID={} UID={} Event={:?}",
        timestamp, process.pid, process.uid, event
    ));

    // AI 분석을 위해 이벤트 버퍼에 추가
    add_to_anomaly_detection_buffer(event);
}
```

### 7. 암호화

#### 민감 데이터 보호
- 메모리 내 패스워드는 즉시 제거
- 암호화 키는 안전한 영역에 보관
- 난수 생성은 암호학적으로 안전한 방법 사용

```rust
pub fn handle_password(password: &[u8]) {
    // 1. 사용
    let hash = hash_password(password);

    // 2. 즉시 제거
    secure_zero(password);

    // 3. 해시만 저장
    store_password_hash(hash);
}

fn secure_zero(buffer: &mut [u8]) {
    for byte in buffer.iter_mut() {
        unsafe {
            core::ptr::write_volatile(byte, 0);
        }
    }
}
```

## 취약점 클래스별 대응

### OWASP Top 10 대응

1. **Injection**: 모든 입력 검증 및 이스케이프
2. **Broken Authentication**: 강력한 인증 메커니즘
3. **Sensitive Data Exposure**: 암호화 및 접근 제어
4. **XML External Entities**: XML 파서 사용 안 함
5. **Broken Access Control**: 모든 접근에 권한 확인
6. **Security Misconfiguration**: 안전한 기본 설정
7. **XSS**: 사용자 출력 이스케이프
8. **Insecure Deserialization**: 신뢰할 수 없는 데이터 역직렬화 금지
9. **Using Components with Known Vulnerabilities**: 의존성 정기 감사
10. **Insufficient Logging**: 포괄적 감사 로깅

## 코드 리뷰 체크리스트

### 모든 PR은 다음을 확인:

- [ ] Unsafe 코드에 안전성 문서화
- [ ] 버퍼 오버플로우 가능성 검토
- [ ] 정수 오버플로우 처리
- [ ] 입력 검증 구현
- [ ] 권한 검사 수행
- [ ] 에러 처리 적절성
- [ ] 민감 데이터 보호
- [ ] 보안 이벤트 로깅
- [ ] 테스트 커버리지 (보안 테스트 포함)

## 침투 테스트

### 정기 테스트 항목
- 버퍼 오버플로우 테스트
- 권한 상승 테스트
- 메모리 손상 테스트
- AI 모델 adversarial 공격
- Fuzzing 테스트

## 보고

보안 취약점 발견 시:
1. 즉시 보안팀에 보고
2. GitHub Security Advisory 사용
3. 공개 전 패치 준비
4. CVE 등록 (필요시)

## 참고 자료

- [Rust Security Guidelines](https://anssi-fr.github.io/rust-guide/)
- [OWASP](https://owasp.org/)
- [CWE](https://cwe.mitre.org/)
