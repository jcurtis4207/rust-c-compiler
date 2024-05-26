#!/bin/bash

gcc target/assembly.s -o target/output
./target/output
echo $?
