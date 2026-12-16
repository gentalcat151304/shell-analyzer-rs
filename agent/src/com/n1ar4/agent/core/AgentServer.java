package com.n1ar4.agent.core;

import java.io.DataInputStream;
import java.io.EOFException;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.InetAddress;
import java.net.ServerSocket;
import java.net.Socket;
import java.nio.charset.StandardCharsets;
import java.util.Map;

/**
 * 指令监听服务：长度分帧 + JSON。
 * 帧格式：4 字节大端长度 + UTF-8 JSON 载荷；一连接一请求，响应后关闭。
 * bind 在 agentmain 线程同步完成，失败即抛（attach 侧可见）。
 */
public final class AgentServer {

    /** 帧长上限：载荷为 MB 级，超限在读缓冲分配前即拒绝，防未认证连接触发大额内存分配 */
    private static final int MAX_FRAME = 32 * 1024 * 1024;
    /** 单连接读帧超时（毫秒） */
    private static final int SESSION_TIMEOUT_MS = 60_000;

    private final RequestHandler handler;
    private final ServerSocket serverSocket;
    private final Thread acceptThread;
    private volatile boolean running;

    private AgentServer(ServerSocket serverSocket, RequestHandler handler) {
        this.serverSocket = serverSocket;
        this.handler = handler;
        this.acceptThread = new Thread(this::acceptLoop, "shell-analyzer-agent");
        this.acceptThread.setDaemon(true);
    }

    public static AgentServer start(String host, int port, String password,
                                    java.lang.instrument.Instrumentation ins) throws IOException {
        ServerSocket ss = new ServerSocket(port, 50, InetAddress.getByName(host));
        AgentServer server = new AgentServer(ss, new RequestHandler(ins, password));
        server.handler.setShutdownHook(server::stop);
        server.running = true;
        server.acceptThread.start();
        System.out.println("[shell-analyzer] agent listening on " + host + ":" + port);
        return server;
    }

    public void stop() {
        running = false;
        try {
            serverSocket.close();
        } catch (IOException ignored) {
            // 关闭失败不影响进程
        }
    }

    private void acceptLoop() {
        while (running) {
            Socket socket;
            try {
                socket = serverSocket.accept();
            } catch (IOException e) {
                if (running) {
                    System.out.println("[shell-analyzer] accept failed: " + e);
                }
                break;
            }
            handle(socket);
        }
        System.out.println("[shell-analyzer] agent stopped");
    }

    private void handle(Socket socket) {
        try {
            socket.setSoTimeout(SESSION_TIMEOUT_MS);
            InputStream in = socket.getInputStream();
            OutputStream out = socket.getOutputStream();
            Map<String, Object> request;
            try {
                request = Json.parseObject(readFrame(in));
            } catch (Throwable t) {
                // 协议层错误：尽力回一个错误帧，然后关闭
                writeFrame(out, Json.err("bad request: " + t));
                return;
            }
            String reply;
            try {
                reply = handler.handle(request);
            } catch (Throwable t) {
                // Error 也拦下（如类缺失），保证 accept 线程不死
                reply = Json.err("handler crashed: " + t);
            }
            writeFrame(out, reply);
        } catch (Throwable t) {
            System.out.println("[shell-analyzer] request failed: " + t);
        } finally {
            try {
                socket.close();
            } catch (IOException ignored) {
                // 已断连
            }
        }
    }

    private static String readFrame(InputStream in) throws IOException {
        DataInputStream d = new DataInputStream(in);
        int len;
        try {
            len = d.readInt();
        } catch (EOFException e) {
            throw new EOFException("empty frame");
        }
        if (len <= 0 || len > MAX_FRAME) {
            throw new IOException("bad frame length: " + len);
        }
        byte[] buf = new byte[len];
        d.readFully(buf);
        return new String(buf, StandardCharsets.UTF_8);
    }

    private static void writeFrame(OutputStream out, String json) throws IOException {
        byte[] buf = json.getBytes(StandardCharsets.UTF_8);
        out.write((buf.length >>> 24) & 0xFF);
        out.write((buf.length >>> 16) & 0xFF);
        out.write((buf.length >>> 8) & 0xFF);
        out.write(buf.length & 0xFF);
        out.write(buf);
        out.flush();
    }
}
