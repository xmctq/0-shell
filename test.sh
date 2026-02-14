#!/bin/bash

echo "Testing 0-shell - All Commands..."
echo "================================="
echo ""

# Build first
echo "Building shell..."
cargo build --release 2>&1 | grep -E "(Compiling|Finished|error)"
BUILD_STATUS=${PIPESTATUS[0]}

if [ $BUILD_STATUS -ne 0 ]; then
    echo "❌ Build failed!"
    exit 1
fi

echo "✅ Build successful"
echo ""

# Detect OS and set executable path
if [[ "$OSTYPE" == "msys" || "$OSTYPE" == "win32" ]]; then
    SHELL_EXEC="./target/release/0-shell.exe"
else
    SHELL_EXEC="./target/release/0-shell"
fi

# Get absolute path before creating test directory
PROJECT_DIR=$(pwd)

# Create test directory
TEST_DIR="shell_test_$$"
mkdir -p "$TEST_DIR"
cd "$TEST_DIR"
TEST_ABS_PATH=$(pwd)

# Create test files
echo "test content" > testfile.txt
echo "line 1" > multiline.txt
echo "line 2" >> multiline.txt

echo "Running tests..."
echo ""

# Run all tests
cat << EOF | ../$SHELL_EXEC
echo === Testing ECHO command ===
echo Hello World
echo test multiple args
echo "quoted string"
echo 'single quotes'
echo ""
echo === Testing PWD command ===
pwd
echo ""
echo === Testing CD command ===
mkdir subdir
cd subdir
pwd
cd ..
pwd
echo Testing cd with no args goes to HOME:
cd
pwd
echo Going back to test directory:
cd $TEST_ABS_PATH
pwd
echo ""
echo === Testing LS command ===
ls
ls -l
ls -a
ls -F
ls -l -a -F
echo ""
echo === Testing MKDIR command ===
mkdir testdir
mkdir testdir2
ls
echo ""
echo === Testing CAT command ===
cat testfile.txt
cat multiline.txt
echo ""
echo === Testing CP command ===
cp testfile.txt copy.txt
ls
cat copy.txt
mkdir copytest
cp testfile.txt copytest/
ls copytest
echo ""
echo === Testing MV command ===
mv copy.txt renamed.txt
ls
cat renamed.txt
mv testdir moved_dir
ls
echo ""
echo === Testing RM command ===
rm renamed.txt
ls
rm -r moved_dir
rm -r testdir2
rm -r copytest
ls
echo ""
echo === Testing Unknown Command ===
invalidcommand
echo ""
echo === Testing CLEAR command ===
clear
echo Screen was cleared!
echo ""
echo === All tests complete! ===
exit
EOF

TEST_STATUS=$?

# Cleanup
cd "$PROJECT_DIR"
rm -rf "$TEST_DIR"

echo ""
echo "================================="
if [ $TEST_STATUS -eq 0 ]; then
    echo "✅ All tests completed successfully!"
else
    echo "⚠️  Tests completed with exit code: $TEST_STATUS"
fi
echo "================================="