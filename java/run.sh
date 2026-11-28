#!/usr/bin/env bash
# Measures the Java WireTransfer with the JDK's built-in Instrumentation API. Needs JDK 17+.
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p out
javac -d out SizeAgent.java Model.java
printf "Premain-Class: SizeAgent\n" > out/manifest.txt
jar cfm out/agent.jar out/manifest.txt -C out SizeAgent.class
java -Xmx2g -javaagent:out/agent.jar \
  --add-opens java.base/java.lang=ALL-UNNAMED \
  --add-opens java.base/java.util=ALL-UNNAMED \
  -cp out Model
