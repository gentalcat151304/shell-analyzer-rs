import jakarta.servlet.*;
import java.io.IOException;
import java.io.PrintWriter;

/** jakarta 版行为靶进程：周期调用 FakeMemShellJakarta.doFilter 并打印走向 */
public class BehaviorTargetJakarta {
    static class Chain implements FilterChain {
        boolean called = false;
        public void doFilter(ServletRequest r, ServletResponse p) { called = true; }
    }
    static class Resp implements ServletResponse {
        String written = "";
        public PrintWriter getWriter() {
            return new PrintWriter(new java.io.StringWriter()) {
                @Override public void write(String s) { written += s; }
            };
        }
        public String getCharacterEncoding() { return "UTF-8"; }
        public void setCharacterEncoding(String e) { }
        public String getContentType() { return null; }
        public void setContentType(String t) { }
        public void setContentLength(int l) { }
        public void setContentLengthLong(long l) { }
        public void setBufferSize(int s) { }
        public int getBufferSize() { return 0; }
        public void flushBuffer() { }
        public void resetBuffer() { }
        public boolean isCommitted() { return false; }
        public void reset() { }
        public void setLocale(java.util.Locale l) { }
        public java.util.Locale getLocale() { return null; }
        public ServletOutputStream getOutputStream() { return null; }
    }
    static class Req implements ServletRequest {
        public Object getAttribute(String n) { return null; }
        public java.util.Enumeration<String> getAttributeNames() { return null; }
        public String getCharacterEncoding() { return null; }
        public void setCharacterEncoding(String e) { }
        public int getContentLength() { return -1; }
        public long getContentLengthLong() { return -1; }
        public String getContentType() { return null; }
        public ServletInputStream getInputStream() { return null; }
        public String getParameter(String n) { return null; }
        public java.util.Enumeration<String> getParameterNames() { return null; }
        public String[] getParameterValues(String n) { return null; }
        public java.util.Map<String, String[]> getParameterMap() { return null; }
        public String getProtocol() { return null; }
        public String getScheme() { return null; }
        public String getServerName() { return null; }
        public int getServerPort() { return 0; }
        public java.io.BufferedReader getReader() { return null; }
        public String getRemoteAddr() { return null; }
        public String getRemoteHost() { return null; }
        public void setAttribute(String n, Object o) { }
        public void removeAttribute(String n) { }
        public java.util.Locale getLocale() { return null; }
        public java.util.Enumeration<java.util.Locale> getLocales() { return null; }
        public boolean isSecure() { return false; }
        public RequestDispatcher getRequestDispatcher(String p) { return null; }
        @Deprecated public String getRealPath(String p) { return null; }
        public int getRemotePort() { return 0; }
        public String getLocalName() { return null; }
        public String getLocalAddr() { return null; }
        public int getLocalPort() { return 0; }
        public ServletContext getServletContext() { return null; }
        public AsyncContext startAsync() { return null; }
        public AsyncContext startAsync(ServletRequest a, ServletResponse b) { return null; }
        public boolean isAsyncStarted() { return false; }
        public boolean isAsyncSupported() { return false; }
        public AsyncContext getAsyncContext() { return null; }
        public DispatcherType getDispatcherType() { return null; }
        public String getRequestId() { return ""; }
        public String getProtocolRequestId() { return ""; }
        public ServletConnection getServletConnection() { return null; }
    }
    public static void main(String[] args) throws Exception {
        Class.forName("FakeMemShellJakarta");
        System.out.println("TARGET_READY");
        while (true) {
            try {
                Filter shell = (Filter) Class.forName("FakeMemShellJakarta").getDeclaredConstructor().newInstance();
                Chain chain = new Chain();
                Resp resp = new Resp();
                shell.doFilter(new Req(), resp, chain);
                if (chain.called) System.out.println("CALL:CHAIN_OK (no write)");
                else if (!resp.written.isEmpty()) System.out.println("CALL:HACKED_WRITE " + resp.written);
                else System.out.println("CALL:NOOP");
            } catch (Throwable t) {
                System.out.println("CALL:ERR " + t);
            }
            System.out.flush();
            Thread.sleep(2000);
        }
    }
}
