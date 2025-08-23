#!/bin/bash

echo "Testing 0-shell - All Commands..."
echo "================================="

# Build first
echo "Building shell..."
cargo build --release
echo ""

# Create a test file for cat/cp/mv tests
echo "test content" > testfile.txt

# Test all commands with readable format
cat << 'EOF' | ./target/release/0-shell.exe
echo === Testing ECHO command ===
echo Hello World
echo
echo test multiple args
echo

echo === Testing PWD command ===
pwd
echo

echo === Testing LS command ===
ls
ls -l
ls -a  
ls -F
echo

echo === Testing MKDIR command ===
mkdir testdir
mkdir -p deep/nested/dir
ls
echo

echo === Testing CAT command ===
cat testfile.txt
echo

echo === Testing CP command ===
cp testfile.txt copy.txt
cp -r testdir copydir
ls
echo

echo === Testing MV command ===
mv copy.txt renamed.txt
ls
echo

echo === Testing CD command ===
cd testdir
pwd
cd ..
echo

echo === Testing RM command ===
rm renamed.txt
rm testfile.txt
rm -r testdir
rm -r copydir
rm -r deep
ls
echo

echo === All tests complete! ===
exit
EOF

echo ""
echo "All commands tested!"