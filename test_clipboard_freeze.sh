#!/bin/bash
# Test script to reproduce clipboard freeze issue
#
# Usage:
#   1. Run this script in a ghostty terminal
#   2. Select all text (Ctrl+Shift+A or triple-click drag)
#   3. Copy (Ctrl+Shift+C)
#   4. Observe if the UI freezes
#
# The script generates progressively larger outputs to find the freeze threshold.

set -e

# Generate test content of specified size (in KB)
generate_content() {
    local size_kb=$1
    local chars=$((size_kb * 1024))

    # Generate text with mixed content (like a real terminal session)
    echo "=== Test content: ${size_kb}KB ==="
    echo "Generated at: $(date)"
    echo ""

    # Generate lines with varying content
    local line_num=0
    local total_chars=0
    while [ $total_chars -lt $chars ]; do
        # Mix of different line types to simulate real terminal output
        case $((line_num % 5)) in
            0) line="[$line_num] INFO: Processing request with id=$(openssl rand -hex 8 2>/dev/null || echo "random-$RANDOM")" ;;
            1) line="[$line_num] DEBUG: Variable state: foo=bar, count=$line_num, status=active" ;;
            2) line="[$line_num] $(printf '%*s' 80 '' | tr ' ' '=')" ;;
            3) line="[$line_num] Long line with lots of text to simulate log output from a verbose application that writes detailed messages" ;;
            4) line="[$line_num] Short" ;;
        esac
        echo "$line"
        total_chars=$((total_chars + ${#line} + 1))
        line_num=$((line_num + 1))
    done

    echo ""
    echo "=== End of ${size_kb}KB test content ==="
    echo "Total lines: $line_num"
}

# Main test sequence
echo "Clipboard Freeze Test"
echo "====================="
echo ""
echo "This test generates large amounts of text to test clipboard performance."
echo "After each batch, select all and copy (Ctrl+Shift+C) to test."
echo ""
echo "Press Enter to start with 100KB test..."
read

generate_content 100

echo ""
echo "Press Enter for 500KB test (or Ctrl+C to stop)..."
read

generate_content 500

echo ""
echo "Press Enter for 1MB test (or Ctrl+C to stop)..."
read

generate_content 1000

echo ""
echo "Press Enter for 2MB test (or Ctrl+C to stop)..."
read

generate_content 2000

echo ""
echo "Press Enter for 5MB test - this may freeze unfixed versions (or Ctrl+C to stop)..."
read

generate_content 5000

echo ""
echo "Test complete!"
