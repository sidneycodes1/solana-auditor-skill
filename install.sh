#!/bin/bash

# Colors
GREEN='\033[0;32m'
RED='\033[0;31m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

echo "Installing solana-auditor-skill..."

# Check if SOLANA_AI_KIT_PATH is set
if [ -z "$SOLANA_AI_KIT_PATH" ]; then
  SOLANA_AI_KIT_PATH="$HOME/.solana-ai-kit"
  echo "SOLANA_AI_KIT_PATH not set. Using default: $SOLANA_AI_KIT_PATH"
fi

# Create skills directory if it doesn't exist
mkdir -p "$SOLANA_AI_KIT_PATH/skills"

# Symlink this skill
SKILL_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ln -sf "$SKILL_DIR" "$SOLANA_AI_KIT_PATH/skills/solana-auditor-skill"

# Ensure the audit directory exists in the skill directory
mkdir -p "$SKILL_DIR/audit"

echo -e "${GREEN}✓ Skill installed at $SOLANA_AI_KIT_PATH/skills/solana-auditor-skill${NC}"

# Check dependencies (warn if missing, don't fail)
echo ""
echo "Checking optional dependencies..."

dependencies=("rustc" "cargo" "cargo-audit" "soteria" "trident" "qed-cli")
for dep in "${dependencies[@]}"; do
  if command -v "$dep" &> /dev/null; then
    echo -e "${GREEN}✓ $dep found${NC}"
  else
    echo -e "${YELLOW}⚠ $dep not found (optional, skill will gracefully skip)${NC}"
  fi
done

echo ""
echo -e "${GREEN}Installation complete. You're ready to audit!${NC}"
echo "Usage: prompt your agent with 'audit my [program]' or 'threat model for...'."
