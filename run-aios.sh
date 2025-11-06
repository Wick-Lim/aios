#!/bin/bash
# AIOS 실행 스크립트
# 깜빡임을 최소화하고 빠르게 부팅

echo "================================================"
echo "  AIOS - AI-Powered Operating System"
echo "================================================"
echo ""
echo "🚀 Starting AIOS in QEMU..."
echo ""
echo "💡 팁:"
echo "   - BIOS/iPXE 메시지는 곧 사라집니다"
echo "   - 2-3초 후 노란색 AIOS 화면이 나타납니다"
echo "   - 키보드로 문자를 입력해보세요"
echo "   - Ctrl+C 또는 창 닫기로 종료"
echo ""

# QEMU 옵션 설명:
# -m 128M          : 메모리 128MB (충분히 빠름)
# -cpu host        : 호스트 CPU 사용 (더 빠름)
# -enable-kvm      : KVM 가속 (macOS는 불가, Linux만)
# -display sdl     : SDL 디스플레이 (깜빡임 적음)
# -no-reboot       : 크래시 시 재부팅 안 함

qemu-system-x86_64 \
  -drive format=raw,file=target/x86_64-aios/release/bootimage-aios.bin \
  -m 128M \
  -no-reboot \
  -device isa-debug-exit,iobase=0xf4,iosize=0x04 \
  "$@"

echo ""
echo "AIOS 종료됨"
