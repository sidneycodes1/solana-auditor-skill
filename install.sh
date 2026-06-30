#!/bin/bash

# Colors
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m'

echo "Installing solana-auditor-skill..."

# Determine Solana AI Kit path
if [ -z "$SOLANA_AI_KIT_PATH" ]; then
  SOLANA_AI_KIT_PATH="$HOME/.solana-ai-kit"
fi

# Create skills directory
mkdir -p "$SOLANA_AI_KIT_PATH/skills"

# Get absolute path of this script's directory
SKILL_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# Symlink
ln -sf "$SKILL_DIR" "$SOLANA_AI_KIT_PATH/skills/solana-auditor-skill"

echo -e "${GREEN}✓ Skill installed at $SOLANA_AI_KIT_PATH/skills/solana-auditor-skill${NC}"

# Check dependencies
echo ""
echo "Checking optional dependencies..."

deps=("rustc" "cargo" "cargo-audit")
for dep in "${deps[@]}"; do
  if command -v "$dep" &> /dev/null; then
    echo -e "${GREEN}✓ $dep${NC}"
  else
    echo -e "${YELLOW}⚠ $dep (optional)${NC}"
  fi
done

echo ""
echo -e "${GREEN}Setup complete!${NC}"
echo "Usage: Open Claude Code/Cursor and type: 'Audit my program at [path]'"
