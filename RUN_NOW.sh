#!/bin/bash

echo "════════════════════════════════════════════════════════════"
echo "  AIOS 실행하기"
echo "════════════════════════════════════════════════════════════"
echo ""
echo "💡 화면 깜빡임은 처음 2-3초만 나타납니다."
echo "   곧 안정적인 노란색 AIOS 화면이 보일 겁니다!"
echo ""
echo "🎮 실행 후:"
echo "   - 키보드를 눌러서 입력 테스트"
echo "   - Cmd+Q (macOS) 또는 Ctrl+Alt+Q (Linux)로 종료"
echo ""
echo "════════════════════════════════════════════════════════════"
echo ""
read -p "Enter 키를 눌러서 AIOS 실행 ► "

qemu-system-x86_64 \
  -drive format=raw,file=target/x86_64-aios/release/bootimage-aios.bin \
  -m 256M

echo ""
echo "AIOS 종료됨. 감사합니다!"
