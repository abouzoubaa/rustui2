#!/usr/bin/env bash
# Run the original GitHub step and retain its status while recording counts.
/bin/bash -e "$1" 2>&1 | tee "$RUNNER_TEMP/rustui-source-check.log"
exit "${PIPESTATUS[0]}"
