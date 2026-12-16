package com.n1ar4.agent.core;

/**
 * 内存马类型。list 按此过滤已加载类，kill 按此选择字节码改写策略。
 * 判定逻辑与原版一致：用类自己的 ClassLoader（缺失时回退上下文 ClassLoader）
 * 加载对应接口，再做 isAssignableFrom。
 * 兼容 javax.servlet（Tomcat 9-）与 jakarta.servlet（Tomcat 10+）两套命名空间。
 */
public enum ClassKind {

    ALL("all"),
    FILTER("filters", "javax.servlet.Filter", "jakarta.servlet.Filter"),
    SERVLET("servlets", "javax.servlet.Servlet", "jakarta.servlet.Servlet"),
    LISTENER("listeners", "javax.servlet.ServletRequestListener", "jakarta.servlet.ServletRequestListener"),
    VALVE("valves", "org.apache.catalina.Valve"),
    /** 注入型：通过 Instrumentation 注册 ClassFileTransformer 改写其它类字节码的内存马 */
    TRANSFORMER("transformers", "java.lang.instrument.ClassFileTransformer");

    /** 协议里的 kind 字段取值 */
    public final String wire;
    /** 对应的接口全名（多命名空间）；空表示不过滤 */
    public final String[] ifaces;

    ClassKind(String wire, String... ifaces) {
        this.wire = wire;
        this.ifaces = ifaces;
    }

    public static ClassKind fromWire(String wire) {
        for (ClassKind k : values()) {
            if (k.wire.equals(wire)) {
                return k;
            }
        }
        return null;
    }

    /** kill 用的 kind 取值（单数）与 list 的 kind（复数）不同，单独映射 */
    public static ClassKind fromKillWire(String wire) {
        if (wire == null) {
            return null;
        }
        switch (wire) {
            case "filter": return FILTER;
            case "servlet": return SERVLET;
            case "listener": return LISTENER;
            case "valve": return VALVE;
            case "transformer": return TRANSFORMER;
            default: return null;
        }
    }
}
