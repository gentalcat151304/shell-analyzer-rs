#!/bin/bash
# 四类内存马（Filter/Servlet/Listener/Valve）查杀行为验证
here=$(cd "$(dirname "$0")" && pwd); REPO=$(cd "$here/.." && pwd)
# 本机路径集中放 tests/local.env（不入库）：S/WORKDIR/ALLKINDS_WORKDIR，SA=客户端 exe（可选）
[ -f "$here/local.env" ] && . "$here/local.env"
: "${S:?未设置 S（java_sdk 根目录），请参照 tests/local.env.example 配置 tests/local.env}"
: "${WORKDIR:?未设置 WORKDIR（测试工作目录），请参照 tests/local.env.example 配置 tests/local.env}"
WORKDIR=${ALLKINDS_WORKDIR:-$WORKDIR}
SA=${SA:-$REPO/target/release/shell-analyzer.exe}
cd "$WORKDIR" || exit 1
J17=$S/java/openjdk-17/bin/java.exe
PORT=10301

taskkill //F //IM java.exe >/dev/null 2>&1; sleep 1
"$J17" -cp "classes;servlet-api.jar;catalina.jar" AllKindsTarget > allkinds.log 2>&1 &
sleep 6

echo "=== 查杀前行为 ==="
grep -E "^(FILTER|SERVLET|LISTENER|VALVE):" allkinds.log | tail -4

PID=$("$SA" ps --plain | grep AllKindsTarget | cut -f1 | head -1)
echo "TARGET_PID=$PID"
"$SA" inject --pid "$PID" -P abc12345 --port $PORT || { echo INJECT_FAIL; exit 1; }
sleep 2

echo ""
echo "=== 各类型枚举（只列 Fake* 样本）==="
for k in filters servlets listeners valves; do
  printf "%-10s " "$k:"
  "$SA" list --kind "$k" --port $PORT -P abc12345 | grep -i "Fake" | tr '\n' ' '
  echo
done

echo ""
echo "=== 逐个查杀 ==="
"$SA" kill --kind filter   --class FakeMemShell      --port $PORT -P abc12345
"$SA" kill --kind servlet  --class FakeServletShell  --port $PORT -P abc12345
"$SA" kill --kind listener --class FakeListenerShell --port $PORT -P abc12345
"$SA" kill --kind valve    --class FakeValveShell    --port $PORT -P abc12345

sleep 5
echo ""
echo "=== 查杀后行为 ==="
grep -E "^(FILTER|SERVLET|LISTENER|VALVE):" allkinds.log | tail -4

"$SA" shutdown --port $PORT -P abc12345 >/dev/null 2>&1
taskkill //F //IM java.exe >/dev/null 2>&1
echo ""
echo "ALLKINDS DONE"
