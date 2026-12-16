package com.n1ar4.agent.core;

import java.util.Arrays;
import java.util.List;
import java.util.Map;

/**
 * Json 解析/序列化自检（无外部依赖，Java 8）：main 直接断言，
 * 失败计数非零即以非零码退出。由 agent\test.cmd 编译运行。
 * 覆盖：基本类型、转义与往返、响应形状、非法输入拒绝、嵌套深度上限。
 */
public final class JsonTest {

    private static int failures;

    public static void main(String[] args) {
        // --- 基本类型与嵌套 ---
        Map<String, Object> obj = Json.parseObject(
                "{\"cmd\":\"ping\",\"pass\":\"p4ss\",\"n\":3,\"neg\":-12,"
                        + "\"f\":1.5,\"exp\":1e3,\"b\":true,\"z\":null,\"arr\":[1,\"two\",null]}");
        check("ping".equals(obj.get("cmd")), "object string value");
        check("p4ss".equals(obj.get("pass")), "object password value");
        check(Long.valueOf(3L).equals(obj.get("n")), "integer as Long");
        check(Long.valueOf(-12L).equals(obj.get("neg")), "negative integer");
        check(Double.valueOf(1.5).equals(obj.get("f")), "float as Double");
        check(Double.valueOf(1000.0).equals(obj.get("exp")), "exponent as Double");
        check(Boolean.TRUE.equals(obj.get("b")), "boolean literal");
        check(obj.get("z") == null, "null literal");
        check(obj.get("arr") instanceof List<?> && ((List<?>) obj.get("arr")).size() == 3,
                "array nesting");

        // --- 标准转义与 \\u 转义 ---
        Map<String, Object> esc = Json.parseObject(
                "{\"s\":\"A\\n\\t\\\"\\\\\\/\\u4e2d\\b\\f\\r\"}");
        check("A\n\t\"\\/中\b\f\r".equals(esc.get("s")), "standard and unicode escapes");

        // --- escape 序列化往返 ---
        String raw = "\u0001\\\"\n中\t";
        Map<String, Object> round = Json.parseObject("{\"v\":" + Json.str(raw) + "}");
        check(raw.equals(round.get("v")), "escape roundtrip");
        check("\\u0007".equals(Json.escape("\u0007")), "control char escaped as \\uXXXX");

        // --- 响应形状（ok/err/strList 与客户端解析约定） ---
        Map<String, Object> okResp = Json.parseObject(Json.ok("{\"a\":1}"));
        check(Boolean.TRUE.equals(okResp.get("ok")), "ok envelope");
        Map<String, Object> errResp = Json.parseObject(Json.err("bad request: x"));
        check(Boolean.FALSE.equals(errResp.get("ok")), "err envelope ok flag");
        check("bad request: x".equals(errResp.get("error")), "err envelope message");
        Map<String, Object> listResp = Json.parseObject(
                Json.strList("classes", Arrays.asList("a.b", "c.d")));
        check(listResp.get("classes") instanceof List<?> && ((List<?>) listResp.get("classes")).size() == 2,
                "strList shape");

        // --- 非法输入必须抛出 ---
        expectThrows(() -> Json.parse("{\"a\":1} x"), "trailing content rejected");
        expectThrows(() -> Json.parse("{\"a\":\"abc"), "unclosed string rejected");
        expectThrows(() -> Json.parse("{\"a\":\"\\q\"}"), "bad escape rejected");
        expectThrows(() -> Json.parse("[1,]"), "trailing comma rejected");
        expectThrows(() -> Json.parse("{\"a\"}"), "missing colon rejected");
        expectThrows(() -> Json.parse("nul"), "bad literal rejected");
        expectThrows(() -> Json.parse("{\"a\":1"), "unclosed object rejected");

        // --- 嵌套深度上限（65 层必须拒绝，防恶意深嵌套打栈；64 层应正常接受） ---
        StringBuilder deep = new StringBuilder();
        for (int i = 0; i < 65; i++) {
            deep.append('[');
        }
        deep.append('1');
        for (int i = 0; i < 65; i++) {
            deep.append(']');
        }
        expectThrows(() -> Json.parse(deep.toString()), "depth limit enforced");
        // 深度计数含叶子值：N 层数组产生 N+1 次 parseValue，63 层恰好压线可接受
        StringBuilder within = new StringBuilder();
        for (int i = 0; i < 63; i++) {
            within.append('[');
        }
        within.append('1');
        for (int i = 0; i < 63; i++) {
            within.append(']');
        }
        Object inner = Json.parse(within.toString());
        Object leaf = inner;
        while (leaf instanceof List<?>) {
            leaf = ((List<?>) leaf).get(0);
        }
        check(inner instanceof List<?> && leaf instanceof Long,
                "depth within limit accepted");

        // --- 超长整数回退 Double ---
        check(Json.parse("99999999999999999999") instanceof Double, "overflow integer to Double");

        if (failures > 0) {
            System.out.println("JSON_TEST_FAILED failures=" + failures);
            System.exit(1);
        }
        System.out.println("JSON_TEST_OK");
    }

    private static void check(boolean cond, String name) {
        if (cond) {
            System.out.println("ok   " + name);
        } else {
            failures++;
            System.out.println("FAIL " + name);
        }
    }

    private static void expectThrows(Runnable r, String name) {
        try {
            r.run();
            failures++;
            System.out.println("FAIL " + name + " (no exception)");
        } catch (RuntimeException expected) {
            System.out.println("ok   " + name);
        }
    }
}
