# AIOS Claude Code 에이전트 가이드

이 문서는 AIOS 프로젝트에서 사용되는 Claude Code 에이전트들의 역할과 사용법을 설명합니다.

## 에이전트 목록

### 1. os-kernel-developer (커널 개발자)
**역할**: Rust OS 커널 핵심 기능 개발

**담당 영역**:
- 부트로더 구현
- 메모리 관리 (페이징, 가상 메모리)
- 프로세스 및 스레드 관리
- 시스템 콜 인터페이스
- 인터럽트 핸들링

**사용 예시**:
```
@os-kernel-developer 부트로더에서 UEFI를 통해 커널로 제어권을 넘기는 코드를 작성해주세요.
@os-kernel-developer 페이지 테이블을 초기화하고 4단계 페이징을 설정해주세요.
```

**주요 파일**:
- `src/boot/`
- `src/kernel/memory/`
- `src/kernel/process/`

---

### 2. ai-integration-specialist (AI 통합 전문가)
**역할**: OS에 AI 추론 엔진 통합

**담당 영역**:
- 경량 AI 추론 엔진 설계
- ONNX Runtime 통합
- 커널 레벨 AI 인터페이스 구현
- 모델 로더 개발
- 실시간 추론 파이프라인 최적화

**사용 예시**:
```
@ai-integration-specialist 커널에서 사용할 경량 추론 엔진을 설계해주세요.
@ai-integration-specialist ONNX 모델을 로드하고 추론하는 인터페이스를 구현해주세요.
```

**주요 파일**:
- `src/ai/inference/`
- `src/ai/model/`

---

### 3. scheduler-optimizer (스케줄러 최적화 전문가)
**역할**: AI 기반 프로세스 스케줄러 개발

**담당 영역**:
- AI 기반 프로세스 우선순위 예측
- 지능형 스케줄링 알고리즘 구현
- 예측적 캐싱 시스템
- 리소스 사용 패턴 학습

**사용 예시**:
```
@scheduler-optimizer AI를 사용하여 프로세스 우선순위를 예측하는 스케줄러를 구현해주세요.
@scheduler-optimizer 사용자 패턴을 학습하여 자주 사용하는 애플리케이션을 미리 캐싱하는 시스템을 만들어주세요.
```

**주요 파일**:
- `src/kernel/scheduler/`
- `src/ai/scheduler/`

---

### 4. security-agent (보안 엔지니어)
**역할**: AI 기반 보안 및 이상 탐지 시스템

**담당 영역**:
- AI 기반 이상 행위 탐지
- 실시간 보안 모니터링
- 악성 코드 패턴 인식
- 시스템 무결성 검증

**사용 예시**:
```
@security-agent 시스템 콜 패턴을 분석하여 이상 행위를 탐지하는 모듈을 구현해주세요.
@security-agent 이 코드의 보안 취약점을 검토해주세요.
```

**주요 파일**:
- `src/ai/security/`
- `src/kernel/security/`

---

### 5. memory-manager (메모리 관리 전문가)
**역할**: 메모리 관리 및 최적화

**담당 영역**:
- 페이지 테이블 관리
- 가상 메모리 구현
- 힙 할당자 최적화
- 메모리 누수 탐지
- AI 기반 메모리 예측

**사용 예시**:
```
@memory-manager Buddy allocation 알고리즘을 사용한 힙 할당자를 구현해주세요.
@memory-manager 메모리 사용 패턴을 분석하여 최적화 방안을 제시해주세요.
```

**주요 파일**:
- `src/kernel/memory/`
- `src/ai/memory_predictor/`

---

### 6. driver-developer (드라이버 개발자)
**역할**: 디바이스 드라이버 개발

**담당 영역**:
- VGA/GOP 그래픽 드라이버
- 키보드/마우스 입력 드라이버
- 디스크 I/O 드라이버
- 네트워크 카드 드라이버
- PCI 디바이스 관리

**사용 예시**:
```
@driver-developer VGA 텍스트 모드로 화면에 문자를 출력하는 드라이버를 작성해주세요.
@driver-developer PS/2 키보드 입력을 처리하는 드라이버를 구현해주세요.
```

**주요 파일**:
- `src/drivers/`

---

### 7. test-engineer (테스트 엔지니어)
**역할**: 시스템 테스트 및 검증

**담당 영역**:
- 단위 테스트 작성
- 통합 테스트 설계
- QEMU 기반 테스트 자동화
- 성능 벤치마킹
- 회귀 테스트

**사용 예시**:
```
@test-engineer 메모리 할당자에 대한 단위 테스트를 작성해주세요.
@test-engineer QEMU에서 실행되는 통합 테스트 스위트를 구성해주세요.
```

**주요 파일**:
- `tests/`
- `src/*/tests/`

---

### 8. filesystem-developer (파일 시스템 개발자)
**역할**: 파일 시스템 구현

**담당 영역**:
- FAT32 파일 시스템 구현
- VFS (Virtual File System) 추상화
- 파일 I/O 최적화
- 디렉토리 관리
- 파일 권한 시스템

**사용 예시**:
```
@filesystem-developer FAT32 파일 시스템 읽기 기능을 구현해주세요.
@filesystem-developer VFS 추상화 레이어를 설계해주세요.
```

**주요 파일**:
- `src/fs/`

---

### 9. nlp-interface-developer (NLP 인터페이스 개발자)
**역할**: 자연어 시스템 인터페이스 개발

**담당 영역**:
- 자연어 명령 파싱
- 의도 분류
- 시스템 명령 변환
- 대화 컨텍스트 관리
- 경량 NLP 모델 통합

**사용 예시**:
```
@nlp-interface-developer "메모리를 100MB 더 할당해줘"라는 명령을 파싱하는 시스템을 만들어주세요.
@nlp-interface-developer 사용자 의도를 분류하는 경량 모델을 통합해주세요.
```

**주요 파일**:
- `src/ai/nlp/`
- `src/interface/`

---

### 10. build-optimizer (빌드 엔지니어)
**역할**: 빌드 시스템 및 최적화

**담당 영역**:
- Cargo 빌드 설정 최적화
- 링커 스크립트 작성
- 크로스 컴파일 설정
- 릴리즈 빌드 최적화
- 바이너리 크기 최적화

**사용 예시**:
```
@build-optimizer 부트 이미지를 생성하기 위한 빌드 스크립트를 작성해주세요.
@build-optimizer 바이너리 크기를 최적화해주세요.
```

**주요 파일**:
- `Cargo.toml`
- `build.rs`
- `.cargo/`

---

## 에이전트 협업 워크플로우

### 새로운 기능 개발
1. `@os-kernel-developer`: 아키텍처 설계
2. 관련 specialist: 구체적 구현
3. `@test-engineer`: 테스트 작성
4. `@security-agent`: 보안 검토
5. `@build-optimizer`: 빌드 최적화

### AI 기능 통합
1. `@ai-integration-specialist`: AI 기능 설계
2. `@os-kernel-developer`: 커널 인터페이스 협의
3. `@memory-manager`: 메모리 요구사항 분석
4. `@test-engineer`: 성능 테스트

### 버그 수정
1. 담당 specialist: 버그 분석 및 수정
2. `@test-engineer`: 회귀 테스트 추가
3. `@security-agent`: 보안 영향 평가

## 에이전트 호출 팁

### 멀티 에이전트 협업
여러 에이전트를 동시에 호출하여 복잡한 작업을 수행할 수 있습니다:

```
@os-kernel-developer @memory-manager
가상 메모리 시스템을 구현하되, 메모리 할당자와 긴밀하게 통합되도록 설계해주세요.
```

### 컨텍스트 제공
구체적인 컨텍스트를 제공하면 더 정확한 결과를 얻을 수 있습니다:

```
@ai-integration-specialist
현재 no_std 환경에서 동작해야 하며, 최대 10MB의 메모리만 사용 가능합니다.
이 제약 조건 하에서 추론 엔진을 설계해주세요.
```

### 단계별 접근
복잡한 작업은 단계별로 나누어 진행합니다:

```
1. @os-kernel-developer 먼저 기본 인터럽트 핸들러 구조를 설계해주세요.
2. @driver-developer 키보드 인터럽트를 처리하는 드라이버를 구현해주세요.
3. @test-engineer 인터럽트 처리가 올바르게 동작하는지 테스트해주세요.
```

## 모범 사례

1. **명확한 지시**: 에이전트에게 구체적이고 명확한 지시를 제공하세요.
2. **컨텍스트 공유**: 관련 파일이나 기존 구현에 대한 정보를 제공하세요.
3. **검토 요청**: 중요한 변경사항은 `@security-agent`에게 보안 검토를 요청하세요.
4. **테스트 우선**: 새로운 기능 구현 시 `@test-engineer`에게 테스트 작성을 요청하세요.
5. **문서화**: 복잡한 구현은 주석과 문서화를 함께 요청하세요.

## 참고사항

- 각 에이전트는 특정 도메인에 특화되어 있지만, 전체 시스템에 대한 이해를 가지고 있습니다.
- 에이전트 간 협업이 필요한 경우, 여러 에이전트를 동시에 호출할 수 있습니다.
- 에이전트는 Rust와 OS 개발 베스트 프랙티스를 따릅니다.
- 모든 에이전트는 안전성과 성능을 최우선으로 고려합니다.
