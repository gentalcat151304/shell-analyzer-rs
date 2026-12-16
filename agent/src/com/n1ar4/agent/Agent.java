package com.n1ar4.agent;

import com.n1ar4.agent.core.AgentServer;

import java.io.IOException;
import java.lang.instrument.Instrumentation;

/**
 * 动态 agent 入口。
 *
 * agentArgs 格式：{@code [host|][port|]password}
 * <ul>
 *   <li>{@code p4ssw0rd} —— 监听 127.0.0.1:10032</li>
 *   <li>{@code 10033|p4ssw0rd} —— 指定端口，仍然只监听回环地址</li>
 *   <li>{@code 0.0.0.0|10033|p4ssw0rd} —— 显式放开监听地址（远程连接用）</li>
 * </ul>
 * 默认只监听 127.0.0.1；需要被其它主机连接时必须显式指定监听地址。
 * 端口被占用或参数非法时直接抛异常，attach 侧能立即看到失败原因。
 * 重复注入会先停掉旧监听再起新监听（密码/端口以最后一次注入为准）。
 */
public class Agent {

    public static final int DEFAULT_PORT = 10032;
    public static final String DEFAULT_HOST = "127.0.0.1";

    private static volatile AgentServer current;

    public static void agentmain(String agentArgs, Instrumentation ins) throws IOException {
        if (agentArgs == null) {
            throw new IllegalArgumentException("usage: [host|][port|]password");
        }
        String args = agentArgs.trim();
        String host = DEFAULT_HOST;
        int port = DEFAULT_PORT;
        String password;
        String[] parts = args.split("\\|", -1);
        if (parts.length >= 3) {
            host = parts[0].trim();
            port = parsePort(parts[1].trim());
            password = parts[2].trim();
        } else if (parts.length == 2) {
            port = parsePort(parts[0].trim());
            password = parts[1].trim();
        } else {
            password = args;
        }
        if (host.isEmpty()) {
            host = DEFAULT_HOST;
        }
        if (password.isEmpty()) {
            throw new IllegalArgumentException("password required");
        }
        AgentServer old = current;
        if (old != null) {
            old.stop();
        }
        current = AgentServer.start(host, port, password, ins);
    }

    private static int parsePort(String text) {
        int port;
        try {
            port = Integer.parseInt(text);
        } catch (NumberFormatException e) {
            throw new IllegalArgumentException("bad port: " + text);
        }
        if (port < 1 || port > 65535) {
            throw new IllegalArgumentException("bad port: " + port);
        }
        return port;
    }
}
