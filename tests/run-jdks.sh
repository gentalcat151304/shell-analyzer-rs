#!/bin/bash
# 多 JDK 适配验证：注入(显式指定与目标同版本的 JDK) -> 查杀 -> 行为验证 -> shutdown
here=$(cd "$(dirname "$0")" && pwd); REPO=$(cd "$here/.." && pwd)
# 本机路径集中放 tests/local.env（不入库）：S=java_sdk 根目录，WORKDIR=测试工作目录，SA=客户端 exe（可选）
[ -f "$here/local.env" ] && . "$here/local.env"
: "${S:?未设置 S（java_sdk 根目录），请参照 tests/local.env.example 配置 tests/local.env}"
: "${WORKDIR:?未设置 WORKDIR（测试工作目录），请参照 tests/local.env.example 配置 tests/local.env}"
SA=${SA:-$REPO/target/debug/shell-analyzer.exe}
cd "$WORKDIR" || exit 1
J8=$S/java/openjdk-8
J17=$S/java/openjdk-17
J21=$S/java/oraclejdk-21
J22=$S/java/openjdk-22
J23=$S/java/oraclejdk-23
J25=$S/java/openjdk-25

cleanup() { taskkill //F //IM java.exe >/dev/null 2>&1; sleep 1; }

run_case() {
  local name=$1 javaexe=$2 cp=$3 mainclass=$4 port=$5 memclass=$6
  cleanup
  echo ""
  echo "=== CASE $name (port $port) ==="
  "$javaexe" -cp "$cp" "$mainclass" > "jdks-$name.log" 2>&1 &
  sleep 5
  local pid
  local jdk_home="${javaexe%/bin/java.exe}"
  pid=$("$SA" ps --jdk "$jdk_home" --plain | grep "$mainclass" | cut -f1 | head -1)
  if [ -z "$pid" ]; then echo "[$name] TARGET NOT FOUND"; cleanup; return 1; fi
  echo "[$name] target pid=$pid"
  # 注入 JDK 必须与目标同大版本（跨大版本 attach 协议不兼容），显式传入
  "$SA" inject --pid "$pid" -P abc12345 --port "$port" --jdk "$jdk_home" || { echo "[$name] INJECT FAIL"; cleanup; return 1; }
  sleep 2
  "$SA" kill --kind filter --class "$memclass" --port "$port" -P abc12345 || echo "[$name] KILL FAIL"
  sleep 5
  echo "[$name] behavior tail:"
  grep -E "CALL:" "jdks-$name.log" | tail -3
  "$SA" shutdown --port "$port" -P abc12345 >/dev/null 2>&1
}

run_case m8            "$J8/bin/java.exe"  ".;servlet-api.jar"                   BehaviorTarget           10101 FakeMemShell
run_case m17           "$J17/bin/java.exe" "m17;servlet-api.jar"                 BehaviorTarget           10102 FakeMemShell
run_case m23           "$J23/bin/java.exe" "m23;servlet-api.jar"                 BehaviorTarget           10103 FakeMemShell
run_case jakarta17     "$J17/bin/java.exe" "mk8-jakarta;jakarta-servlet-api.jar" BehaviorTargetJakarta    10104 FakeMemShellJakarta
run_case m22           "$J22/bin/java.exe" "m22;servlet-api.jar"                 BehaviorTarget           10105 FakeMemShell
run_case vendor8       "$S/java/oraclejdk-1.8.65/bin/java.exe" ".;servlet-api.jar" BehaviorTarget         10106 FakeMemShell
run_case m21           "$J21/bin/java.exe" "m21;servlet-api.jar"                 BehaviorTarget           10107 FakeMemShell
run_case m25           "$J25/bin/java.exe" "m25;servlet-api.jar"                 BehaviorTarget           10108 FakeMemShell
cleanup
echo ""
echo "JDKS DONE"
