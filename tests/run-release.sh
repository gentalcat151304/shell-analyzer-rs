#!/bin/bash
# release 版 CLI 回归：JDK8 与 JDK23 靶机各跑一遍 注入→查杀→行为验证
here=$(cd "$(dirname "$0")" && pwd); REPO=$(cd "$here/.." && pwd)
# 本机路径集中放 tests/local.env（不入库）：S=java_sdk 根目录，WORKDIR=测试工作目录，SA=客户端 exe（可选）
[ -f "$here/local.env" ] && . "$here/local.env"
: "${S:?未设置 S（java_sdk 根目录），请参照 tests/local.env.example 配置 tests/local.env}"
: "${WORKDIR:?未设置 WORKDIR（测试工作目录），请参照 tests/local.env.example 配置 tests/local.env}"
SA=${SA:-$REPO/target/release/shell-analyzer.exe}
cd "$WORKDIR" || exit 1
J8=$S/java/openjdk-8
J23=$S/java/oraclejdk-23

cleanup() { taskkill //F //IM java.exe >/dev/null 2>&1; sleep 1; }

run_case() {
  local name=$1 javaexe=$2 cp=$3 mainclass=$4 port=$5 memclass=$6
  cleanup
  echo ""
  echo "=== RELEASE CASE $name (port $port) ==="
  "$javaexe" -cp "$cp" "$mainclass" > "rel-$name.log" 2>&1 &
  sleep 6
  local pid
  local jdk_home="${javaexe%/bin/java.exe}"
  pid=$("$SA" ps --jdk "$jdk_home" --plain | grep "$mainclass" | cut -f1 | head -1)
  [ -z "$pid" ] && { echo "[$name] TARGET NOT FOUND"; cleanup; return 1; }
  # 注入 JDK 必须与目标同大版本，显式传入
  "$SA" inject --pid "$pid" -P abc12345 --port "$port" --jdk "$jdk_home" || { echo "[$name] INJECT FAIL"; cleanup; return 1; }
  sleep 2
  "$SA" list --kind filters --port "$port" -P abc12345 | head -3
  "$SA" kill --kind filter --class "$memclass" --port "$port" -P abc12345
  sleep 5
  echo "[$name] behavior:"; grep -E "CALL:" "rel-$name.log" | tail -2
  "$SA" shutdown --port "$port" -P abc12345 >/dev/null 2>&1
}

run_case jdk8  "$J8/bin/java.exe"  ".;servlet-api.jar"       BehaviorTarget 10201 FakeMemShell
run_case jdk23 "$J23/bin/java.exe" "m23;servlet-api.jar"   BehaviorTarget 10202 FakeMemShell
cleanup
echo ""
echo "RELEASE REGRESSION DONE"
