package com.n1ar4.agent.core;

import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

/**
 * 极简 JSON 编解码（Java 8 无外部依赖）。
 * 支持：object / array / string(含 unicode 转义与标准转义) / number / boolean / null。
 * 协议消息形状固定，只保证本协议所需的严格子集，不做宽松容错。
 */
public final class Json {

    private Json() {
    }

    // ---------- 解析 ----------

    public static Object parse(String text) {
        Parser p = new Parser(text);
        p.skipWs();
        Object v = p.parseValue();
        p.skipWs();
        if (!p.eof()) {
            throw p.error("trailing content");
        }
        return v;
    }

    @SuppressWarnings("unchecked")
    public static Map<String, Object> parseObject(String text) {
        Object v = parse(text);
        if (!(v instanceof Map)) {
            throw new IllegalArgumentException("expected object");
        }
        return (Map<String, Object>) v;
    }

    private static final class Parser {
        /** 嵌套深度上限：防止恶意深嵌套报文导致栈溢出 */
        private static final int MAX_DEPTH = 64;

        private final String s;
        private int i;
        private int depth;

        Parser(String s) {
            this.s = s;
        }

        boolean eof() {
            return i >= s.length();
        }

        IllegalArgumentException error(String msg) {
            return new IllegalArgumentException("json: " + msg + " at " + i);
        }

        void skipWs() {
            while (i < s.length()) {
                char c = s.charAt(i);
                if (c == ' ' || c == '\t' || c == '\n' || c == '\r') {
                    i++;
                } else {
                    break;
                }
            }
        }

        char peek() {
            if (eof()) {
                throw error("unexpected end");
            }
            return s.charAt(i);
        }

        char next() {
            char c = peek();
            i++;
            return c;
        }

        void expect(char c) {
            if (next() != c) {
                i--;
                throw error("expected '" + c + "'");
            }
        }

        Object parseValue() {
            if (++depth > MAX_DEPTH) {
                throw error("nesting too deep");
            }
            try {
                char c = peek();
                switch (c) {
                    case '{':
                        return parseObj();
                    case '[':
                        return parseArr();
                    case '"':
                        return parseStr();
                    case 't':
                        lit("true");
                        return Boolean.TRUE;
                    case 'f':
                        lit("false");
                        return Boolean.FALSE;
                    case 'n':
                        lit("null");
                        return null;
                    default:
                        return parseNum();
                }
            } finally {
                depth--;
            }
        }

        void lit(String word) {
            if (!s.startsWith(word, i)) {
                throw error("invalid literal");
            }
            i += word.length();
        }

        Map<String, Object> parseObj() {
            expect('{');
            Map<String, Object> m = new LinkedHashMap<>();
            skipWs();
            if (peek() == '}') {
                i++;
                return m;
            }
            while (true) {
                skipWs();
                String k = parseStr();
                skipWs();
                expect(':');
                skipWs();
                m.put(k, parseValue());
                skipWs();
                char c = next();
                if (c == '}') {
                    return m;
                }
                if (c != ',') {
                    throw error("expected ',' or '}'");
                }
            }
        }

        List<Object> parseArr() {
            expect('[');
            List<Object> l = new ArrayList<>();
            skipWs();
            if (peek() == ']') {
                i++;
                return l;
            }
            while (true) {
                skipWs();
                l.add(parseValue());
                skipWs();
                char c = next();
                if (c == ']') {
                    return l;
                }
                if (c != ',') {
                    throw error("expected ',' or ']'");
                }
            }
        }

        String parseStr() {
            expect('"');
            StringBuilder b = new StringBuilder();
            while (true) {
                char c = next();
                if (c == '"') {
                    return b.toString();
                }
                if (c == '\\') {
                    char e = next();
                    switch (e) {
                        case '"': b.append('"'); break;
                        case '\\': b.append('\\'); break;
                        case '/': b.append('/'); break;
                        case 'b': b.append('\b'); break;
                        case 'f': b.append('\f'); break;
                        case 'n': b.append('\n'); break;
                        case 'r': b.append('\r'); break;
                        case 't': b.append('\t'); break;
                        case 'u':
                            if (i + 4 > s.length()) {
                                throw error("bad \\u escape");
                            }
                            b.append((char) Integer.parseInt(s.substring(i, i + 4), 16));
                            i += 4;
                            break;
                        default:
                            throw error("bad escape '\\" + e + "'");
                    }
                } else {
                    b.append(c);
                }
            }
        }

        Object parseNum() {
            int start = i;
            if (peek() == '-') {
                i++;
            }
            while (!eof() && "0123456789.eE+-".indexOf(s.charAt(i)) >= 0) {
                i++;
            }
            String num = s.substring(start, i);
            if (num.isEmpty()) {
                throw error("invalid number");
            }
            if (num.indexOf('.') < 0 && num.indexOf('e') < 0 && num.indexOf('E') < 0) {
                try {
                    return Long.parseLong(num);
                } catch (NumberFormatException ignored) {
                    // fall through to Double
                }
            }
            return Double.parseDouble(num);
        }
    }

    // ---------- 序列化 ----------

    public static String escape(String s) {
        StringBuilder b = new StringBuilder(s.length() + 8);
        for (int k = 0; k < s.length(); k++) {
            char c = s.charAt(k);
            switch (c) {
                case '"': b.append("\\\""); break;
                case '\\': b.append("\\\\"); break;
                case '\b': b.append("\\b"); break;
                case '\f': b.append("\\f"); break;
                case '\n': b.append("\\n"); break;
                case '\r': b.append("\\r"); break;
                case '\t': b.append("\\t"); break;
                default:
                    if (c < 0x20) {
                        b.append(String.format("\\u%04x", (int) c));
                    } else {
                        b.append(c);
                    }
            }
        }
        return b.toString();
    }

    public static String str(String s) {
        return "\"" + escape(s) + "\"";
    }

    /** 手写序列化：response 形状固定（ok/data/error + 列表），避免引入通用 writer 的复杂度。 */
    public static String ok(String dataJson) {
        return "{\"ok\":true,\"data\":" + dataJson + "}";
    }

    public static String err(String message) {
        return "{\"ok\":false,\"error\":" + str(message) + "}";
    }

    public static String strList(String key, List<String> items) {
        StringBuilder b = new StringBuilder();
        b.append("{").append(str(key)).append(":[");
        for (int k = 0; k < items.size(); k++) {
            if (k > 0) {
                b.append(',');
            }
            b.append(str(items.get(k)));
        }
        b.append("]}");
        return b.toString();
    }
}
