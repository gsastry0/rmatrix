#!/bin/bash

# RMatrix Demo Script
# This script demonstrates various features of rmatrix

echo "RMatrix Demo - Rust port of cmatrix with neural network weights"
echo "================================================================="
echo ""

# Build the project first
echo "Building rmatrix..."
cargo build --release
echo ""

# Basic matrix effect
echo "Demo 1: Basic matrix effect (press 'q' to quit)"
echo "Command: ./target/release/rmatrix"
read -p "Press Enter to start, then 'q' to continue to next demo..."
./target/release/rmatrix

echo ""
echo "Demo 2: Matrix with neural network weights (press 'q' to quit)"
echo "Command: ./target/release/rmatrix -w example_weights.txt"
read -p "Press Enter to start, then 'q' to continue to next demo..."
./target/release/rmatrix -w example_weights.txt

echo ""
echo "Demo 3: Rainbow mode with bold characters (press 'q' to quit)" 
echo "Command: ./target/release/rmatrix -rb"
read -p "Press Enter to start, then 'q' to continue to next demo..."
./target/release/rmatrix -rb

echo ""
echo "Demo 4: Lambda mode with custom message (press 'q' to quit)"
echo "Command: ./target/release/rmatrix -m -M 'Rust Matrix Effect'"
read -p "Press Enter to start, then 'q' to continue to next demo..."
./target/release/rmatrix -m -M "Rust Matrix Effect"

echo ""
echo "Demo 5: Classic mode with old-style scrolling (press 'q' to quit)"
echo "Command: ./target/release/rmatrix -co"
read -p "Press Enter to start, then 'q' to exit..."
./target/release/rmatrix -co

echo ""
echo "Demo completed! Try running with --help to see all options:"
echo "./target/release/rmatrix --help"