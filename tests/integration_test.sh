#!/bin/bash

compiler=target/debug/rust_c_compiler
test_data=src/tests/test_data
assembly_file=target/assembly.s
output_file=target/output

setup() {
    cargo clean
    cargo build
}

test_compiler () {
    rm $output_file > /dev/null 2>&1 || true
    $compiler "$1"
    gcc $assembly_file -o $output_file
    $output_file

    rc=$?
    if [[ $rc -ne $2 ]]; then
        echo "FAIL  $1:     $rc should be $2"
    else
        echo "PASS:    $1"
    fi
}

setup
# stage 1
test_compiler "$test_data/stage_1/valid/return_0.c" 0
test_compiler "$test_data/stage_1/valid/return_2.c" 2
test_compiler "$test_data/stage_1/valid/multi_digit.c" 100
# stage 2
test_compiler "$test_data/stage_2/valid/bitwise.c" 243
test_compiler "$test_data/stage_2/valid/bitwise_zero.c" 255
test_compiler "$test_data/stage_2/valid/neg.c" 251
test_compiler "$test_data/stage_2/valid/not_five.c" 0
test_compiler "$test_data/stage_2/valid/not_zero.c" 1
test_compiler "$test_data/stage_2/valid/nested_ops.c" 0
test_compiler "$test_data/stage_2/valid/nested_ops_2.c" 1
