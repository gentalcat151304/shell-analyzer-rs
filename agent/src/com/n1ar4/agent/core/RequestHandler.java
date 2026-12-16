package com.n1ar4.agent.core;

import com.n1ar4.agent.transform.DumpTransformer;
import com.n1ar4.agent.transform.KillTransformer;

import java.lang.instrument.Instrumentation;
import java.util.ArrayList;
import java.util.Base64;
import java.util.List;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

/**
 * 指令分发。所有枚举/查杀均实时基于 {@link Instrumentation#getAllLoadedClasses()}，
 * 修复原版 attach 快照看不到后续加载内存马的问题。
 */
public final class RequestHandler {

    public static final String VERSION = "0.4";

    private final Instrumentation ins;
    private final String password;
    private Runnable shutdownHook;
    /** 已查杀类（class -> kind）。retransform 重放的输入是原始字节码，dump 已查杀类时
     *  若只挂采集器，重放产物=原始字节，查杀会被静默撤销；因此 dump 历史类必须
     *  同步挂 KillTransformer 重放，保住改写结果。 */
    private final Map<String, ClassKind> killed = new ConcurrentHashMap<>();

    public RequestHandler(Instrumentation ins, String password) {
        this.ins = ins;
        this.password = password;
    }

    public void setShutdownHook(Runnable hook) {
        this.shutdownHook = hook;
    }

    public String handle(Map<String, Object> req) {
        String pass = str(req.get("pass"));
        if (!password.equals(pass)) {
            System.out.println("[shell-analyzer] bad password");
            return Json.err("bad password");
        }
        String cmd = str(req.get("cmd"));
        try {
            if ("ping".equals(cmd)) {
                return Json.ok("{\"version\":" + Json.str(VERSION)
                        + ",\"classesLoaded\":" + ins.getAllLoadedClasses().length + "}");
            }
            if ("list".equals(cmd)) {
                return handleList(str(req.get("kind")));
            }
            if ("dump".equals(cmd)) {
                return handleDump(str(req.get("class")));
            }
            if ("kill".equals(cmd)) {
                return handleKill(str(req.get("kind")), str(req.get("class")));
            }
            if ("shutdown".equals(cmd)) {
                Runnable hook = shutdownHook;
                if (hook != null) {
                    hook.run();
                }
                return Json.ok("{\"bye\":true}");
            }
            return Json.err("unknown command: " + cmd);
        } catch (Exception e) {
            return Json.err(e.getClass().getSimpleName() + ": " + e.getMessage());
        }
    }

    private String handleList(String kindWire) {
        ClassKind kind = kindWire == null ? ClassKind.ALL : ClassKind.fromWire(kindWire);
        if (kind == null) {
            return Json.err("unknown kind: " + kindWire);
        }
        List<String> names = new ArrayList<>();
        for (Class<?> c : ins.getAllLoadedClasses()) {
            String name = c.getName();
            // 排除本工具自身与随 fat jar 载入目标 JVM 的 ASM
            // （Dump/Kill 用的 ClassFileTransformer 也在自身之列）
            if (name.startsWith("com.n1ar4.agent.") || name.startsWith("com.n1ar4.loader.")
                    || name.startsWith("org.objectweb.asm.")) {
                continue;
            }
            if (kind == ClassKind.ALL) {
                if (name.startsWith("[") || name.contains("$$Lambda")) {
                    continue;
                }
                names.add(name);
            } else if (isAssignable(c, kind)) {
                names.add(name);
            }
        }
        java.util.Collections.sort(names);
        return Json.ok(Json.strList("classes", names));
    }

    private boolean isAssignable(Class<?> c, ClassKind kind) {
        if (kind.ifaces.length == 0) {
            return true;
        }
        try {
            ClassLoader cl = c.getClassLoader();
            if (cl == null) {
                cl = Thread.currentThread().getContextClassLoader();
            }
            for (String ifaceName : kind.ifaces) {
                Class<?> iface;
                try {
                    iface = cl.loadClass(ifaceName);
                } catch (Exception e) {
                    continue;
                }
                if (iface.isAssignableFrom(c)) {
                    return true;
                }
            }
            return false;
        } catch (Exception e) {
            return false;
        }
    }

    private String handleDump(String className) {
        if (className == null || className.isEmpty()) {
            return Json.err("class required");
        }
        DumpTransformer dumper = new DumpTransformer(className);
        // 已查杀类的 dump：重放输入是原始字节，按注册顺序 dumper 先捕获原始字节（取证），
        // 再挂同参数 KillTransformer 产出改写字节，使重放后的类定义与查杀结果一致。
        KillTransformer rekiller = killed.containsKey(className)
                ? new KillTransformer(killed.get(className), className)
                : null;
        int count = 0;
        try {
            ins.addTransformer(dumper, true);
            if (rekiller != null) {
                ins.addTransformer(rekiller, true);
            }
            for (Class<?> c : ins.getAllLoadedClasses()) {
                if (c.getName().equals(className)) {
                    ins.retransformClasses(c);
                    count++;
                }
            }
        } catch (java.lang.instrument.UnmodifiableClassException e) {
            return Json.err("dump failed: class not modifiable: " + className);
        } finally {
            ins.removeTransformer(dumper);
            if (rekiller != null) {
                ins.removeTransformer(rekiller);
            }
        }
        byte[] data = dumper.data;
        if (count == 0) {
            return Json.err("class not found: " + className);
        }
        if (data == null || data.length == 0) {
            return Json.err("dump failed: no bytecode captured");
        }
        if (rekiller != null && !rekiller.transformed) {
            return Json.err("dump failed: kill rewrite replay error"
                    + (rekiller.error != null ? " (" + rekiller.error + ")" : "")
                    + "; kill effect lost, re-kill required: " + className);
        }
        String b64 = Base64.getEncoder().encodeToString(data);
        return Json.ok("{\"class\":" + Json.str(className)
                + ",\"size\":" + data.length
                + ",\"bytes\":" + Json.str(b64) + "}");
    }

    private String handleKill(String killWire, String className) {
        ClassKind kind = ClassKind.fromKillWire(killWire);
        if (kind == null) {
            return Json.err("unknown kind: " + killWire);
        }
        if (className == null || className.isEmpty()) {
            return Json.err("class required");
        }
        KillTransformer killer = new KillTransformer(kind, className);
        int count = 0;
        try {
            ins.addTransformer(killer, true);
            for (Class<?> c : ins.getAllLoadedClasses()) {
                if (c.getName().equals(className)) {
                    ins.retransformClasses(c);
                    count++;
                }
            }
        } catch (java.lang.instrument.UnmodifiableClassException e) {
            return Json.err("kill failed: class not modifiable: " + className);
        } finally {
            ins.removeTransformer(killer);
        }
        if (count == 0) {
            return Json.err("class not found: " + className);
        }
        if (!killer.transformed) {
            return Json.err("kill failed: bytecode rewrite error"
                    + (killer.error != null ? " (" + killer.error + ")" : ""));
        }
        killed.put(className, kind);
        System.out.println("[shell-analyzer] killed " + killWire + ": " + className
                + " (" + count + " classloader instance(s))");
        return Json.ok("{\"class\":" + Json.str(className)
                + ",\"kind\":" + Json.str(killWire)
                + ",\"instances\":" + count + "}");
    }

    private static String str(Object o) {
        return o instanceof String ? (String) o : null;
    }
}
