#!/bin/bash
# 构建 Tomcat 10.1 验证用 webapp（需要 JDK 11+ 与 Tomcat 10.1 发行目录）
# 用法: build-tomcat10-app.sh <JDK_HOME> <TOMCAT_HOME> [输出目录]
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
JDK=${1:?JDK_HOME}
TOMCAT=${2:?TOMCAT_HOME}
OUT=${3:-$HERE/tomcat10-app/webapp}

# Windows 版 javac 需要 Windows 路径
WIN() { cygpath -w "$1"; }
CP="$(WIN "$TOMCAT/lib")\*"
SRC=$(WIN "$HERE/tomcat10-app/src/shelltest")
OUTW=$(WIN "$OUT")

rm -rf "$OUT/WEB-INF/classes"
mkdir -p "$OUT/WEB-INF/classes"
"$JDK/bin/javac.exe" -encoding UTF-8 -cp "$CP" -d "$OUTW/WEB-INF/classes" "$SRC"/*.java
echo "APP_BUILT $OUT"
