import javax.servlet.*;
import java.io.IOException;
import java.io.PrintWriter;
import java.util.Enumeration;
import java.util.Locale;

/**
 * 行为靶进程：每 2 秒调用一次 FakeMemShell.doFilter（带记录型 mock chain），
 * 打印实际走向：HACKED_WRITE 或 CHAIN_OK。用于判定查杀是否真正生效。
 */
public class BehaviorTarget {

    /** 记录型 FilterChain */
    static class RecordingChain implements FilterChain {
        boolean called = false;

        @Override
        public void doFilter(ServletRequest request, ServletResponse response)
                throws IOException, ServletException {
            called = true;
        }
    }

    /** 空实现 ServletRequest */
    static class NullRequest implements ServletRequest {
        public Object getAttribute(String name) { return null; }
        public Enumeration<String> getAttributeNames() { return null; }
        public String getCharacterEncoding() { return null; }
        public void setCharacterEncoding(String env) { }
        public int getContentLength() { return -1; }
        public long getContentLengthLong() { return -1L; }
        public String getContentType() { return null; }
        public ServletInputStream getInputStream() throws IOException { return null; }
        public String getParameter(String name) { return null; }
        public Enumeration<String> getParameterNames() { return null; }
        public String[] getParameterValues(String name) { return null; }
        public java.util.Map<String, String[]> getParameterMap() { return null; }
        public String getProtocol() { return null; }
        public String getScheme() { return null; }
        public String getServerName() { return null; }
        public int getServerPort() { return 0; }
        public java.io.BufferedReader getReader() throws IOException { return null; }
        public String getRemoteAddr() { return null; }
        public String getRemoteHost() { return null; }
        public void setAttribute(String name, Object o) { }
        public void removeAttribute(String name) { }
        public Locale getLocale() { return null; }
        public Enumeration<Locale> getLocales() { return null; }
        public boolean isSecure() { return false; }
        public RequestDispatcher getRequestDispatcher(String path) { return null; }
        @Deprecated
        public String getRealPath(String path) { return null; }
        public int getRemotePort() { return 0; }
        public String getLocalName() { return null; }
        public String getLocalAddr() { return null; }
        public int getLocalPort() { return 0; }
        public ServletContext getServletContext() { return null; }
        public AsyncContext startAsync() { return null; }
        public AsyncContext startAsync(ServletRequest req, ServletResponse resp) { return null; }
        public boolean isAsyncStarted() { return false; }
        public boolean isAsyncSupported() { return false; }
        public AsyncContext getAsyncContext() { return null; }
        public DispatcherType getDispatcherType() { return null; }
    }

    /** 记录写入内容的 ServletResponse */
    static class RecordingResponse implements ServletResponse {
        String written = "";
        public void flushBuffer() throws IOException { }
        public int getBufferSize() { return 0; }
        public String getCharacterEncoding() { return "UTF-8"; }
        public String getContentType() { return null; }
        public Locale getLocale() { return null; }
        public ServletOutputStream getOutputStream() throws IOException { return null; }
        public PrintWriter getWriter() throws IOException {
            return new PrintWriter(new java.io.StringWriter()) {
                @Override
                public void write(String s) {
                    written += s;
                }
            };
        }
        public boolean isCommitted() { return false; }
        public void reset() { }
        public void resetBuffer() { }
        public void setBufferSize(int size) { }
        public void setCharacterEncoding(String charset) { }
        public void setContentLength(int len) { }
        public void setContentLengthLong(long len) { }
        public void setContentType(String type) { }
        public void setLocale(Locale loc) { }
    }

    public static void main(String[] args) throws Exception {
        Class.forName("FakeMemShell");
        System.out.println("TARGET_READY");
        while (true) {
            try {
                Filter shell = (Filter) Class.forName("FakeMemShell").getDeclaredConstructor().newInstance();
                RecordingChain chain = new RecordingChain();
                RecordingResponse resp = new RecordingResponse();
                shell.doFilter(new NullRequest(), resp, chain);
                if (chain.called) {
                    System.out.println("CALL:CHAIN_OK " + (resp.written.isEmpty() ? "(no write)" : "also wrote:" + resp.written));
                } else if (!resp.written.isEmpty()) {
                    System.out.println("CALL:HACKED_WRITE " + resp.written);
                } else {
                    System.out.println("CALL:NOOP");
                }
            } catch (Throwable t) {
                System.out.println("CALL:ERR " + t);
            }
            System.out.flush();
            Thread.sleep(2000);
        }
    }
}
