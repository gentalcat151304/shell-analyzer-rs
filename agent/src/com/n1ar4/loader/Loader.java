package com.n1ar4.loader;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.IOException;
import java.lang.reflect.InvocationTargetException;
import java.net.URL;
import java.net.URLClassLoader;
import java.nio.charset.StandardCharsets;

/**
 * 注入助手：自包含 attach 客户端，JDK 版本差异在本类内消化，客户端无需按版本拼 classpath。
 *
 * 用法：
 * <ul>
 *   <li>{@code java -jar agent.jar <pid> "[host|][port|]password"} —— 两参，agent.jar 按本类代码源自定位</li>
 *   <li>{@code java -cp agent.jar com.n1ar4.loader.Loader <pid> <agent.jar> "[host|][port|]password"}
 *       —— 三参，agent 参数显式传入</li>
 *   <li>客户端内嵌流程：第三参传 {@code -}，agent 参数改从 stdin 读取（避免密码进进程命令行）</li>
 * </ul>
 *
 * attach API 兼容：
 * <ul>
 *   <li>JDK 9+ —— jdk.attach 模块默认解析，直接反射调用</li>
 *   <li>JDK 8 —— 按 java.home 探测 lib/tools.jar（兼容 {@code <jdk>/jre} 布局的 ../lib/tools.jar）反射装载</li>
 *   <li>JRE 8 / 缺 jdk.attach 模块的定制运行时 —— 不支持，报错说明原因</li>
 * </ul>
 *
 * stdout 以 LOAD_OK / LOAD_ERR 标记结果，供客户端机读；诊断信息走 stderr。
 * 需与目标 JVM 大版本一致（跨大版本 attach 协议不兼容），所用 java 由调用方指定。
 */
public class Loader {

    public static void main(String[] args) {
        String pid;
        String agentJar;
        String agentArgsSlot;
        if (args.length == 3) {
            pid = args[0];
            agentJar = args[1];
            agentArgsSlot = args[2];
        } else if (args.length == 2) {
            pid = args[0];
            agentArgsSlot = args[1];
            agentJar = selfJar();
            if (agentJar == null) {
                System.out.println("LOAD_ERR usage: Loader <pid> <agent.jar> [-|agentArgs]"
                        + "（无法从代码源定位 agent.jar，请显式传入）");
                System.exit(2);
                return;
            }
        } else {
            System.out.println("LOAD_ERR usage: Loader <pid> [agent.jar] [-|agentArgs]");
            System.exit(2);
            return;
        }
        try {
            String agentArgs = resolveAgentArgs(agentArgsSlot);
            Class<?> vmClass = findVirtualMachine();
            Object vm = vmClass.getMethod("attach", String.class).invoke(null, pid);
            // 反射查找固定落在导出类 com.sun.tools.attach.VirtualMachine 上，
            // 运行时实现类（如 sun.tools.attach.HotSpotVirtualMachine）不在导出包内，
            // 不能用 vm.getClass() 做方法查找，否则 JDK 9+ 模块系统拒绝访问。
            vmClass.getMethod("loadAgent", String.class, String.class).invoke(vm, agentJar, agentArgs);
            vmClass.getMethod("detach").invoke(vm);
            System.out.println("LOAD_OK");
        } catch (InvocationTargetException e) {
            fail(e.getCause() != null ? e.getCause() : e);
        } catch (Throwable t) {
            fail(t);
        }
    }

    private static void fail(Throwable t) {
        System.out.println("LOAD_ERR " + t);
        System.exit(1);
    }

    /** {@code -} 表示 agent 参数从 stdin 读取（客户端经此传密码，避免明文进进程命令行）。 */
    private static String resolveAgentArgs(String slot) throws IOException {
        if (!"-".equals(slot)) {
            return slot;
        }
        ByteArrayOutputStream buf = new ByteArrayOutputStream();
        byte[] chunk = new byte[256];
        int n;
        while ((n = System.in.read(chunk)) != -1) {
            buf.write(chunk, 0, n);
        }
        return new String(buf.toByteArray(), StandardCharsets.UTF_8).trim();
    }

    /**
     * 定位 attach API：JDK 9+ 从模块加载；JDK 8 反射装载 java.home 探测出的 tools.jar。
     * 诊断信息走 stderr；找不到时抛异常，由调用方统一报 LOAD_ERR。
     */
    private static Class<?> findVirtualMachine() throws Exception {
        try {
            Class<?> vm = Class.forName("com.sun.tools.attach.VirtualMachine");
            System.err.println("[loader] java " + System.getProperty("java.version")
                    + "，attach API 来自 jdk.attach 模块");
            return vm;
        } catch (ClassNotFoundException ignored) {
            // 继续按 JDK 8 布局探测 tools.jar
        }
        if (!"1.8".equals(System.getProperty("java.specification.version"))) {
            throw new IllegalStateException(
                    "当前运行时不含 jdk.attach 模块，无法 attach：请换用完整 JDK 运行 Loader");
        }
        File home = new File(System.getProperty("java.home"));
        File[] candidates = {
            new File(home, "../lib/tools.jar"), // Oracle/OpenJDK 8 布局：java.home = <jdk>/jre
            new File(home, "lib/tools.jar"),    // java.home 即 JDK 根的发行版
        };
        for (File jar : candidates) {
            if (!jar.isFile()) {
                continue;
            }
            System.err.println("[loader] java " + System.getProperty("java.version")
                    + "，attach API 来自 " + jar.getCanonicalPath());
            URLClassLoader ucl = new URLClassLoader(
                    new URL[]{jar.toURI().toURL()}, Loader.class.getClassLoader());
            return Class.forName("com.sun.tools.attach.VirtualMachine", true, ucl);
        }
        throw new IllegalStateException(
                "JDK 8 未找到 lib/tools.jar（JRE 8 无 attach API）：请改用 JDK 8 完整版或 JDK 9+ 的 java");
    }

    /** 两参模式下从本类的代码源定位 agent.jar（java -jar 与 java -cp 直指 jar 均适用）。 */
    private static String selfJar() {
        try {
            File f = new File(Loader.class.getProtectionDomain()
                    .getCodeSource().getLocation().toURI());
            return f.isFile() ? f.getCanonicalPath() : null;
        } catch (Throwable t) {
            return null;
        }
    }
}
