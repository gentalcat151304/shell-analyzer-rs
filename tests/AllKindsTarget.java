import javax.servlet.Filter;
import javax.servlet.FilterChain;
import javax.servlet.ServletRequest;
import javax.servlet.ServletResponse;
import javax.servlet.ServletRequestEvent;
import org.apache.catalina.Valve;
import org.apache.catalina.connector.Request;
import org.apache.catalina.connector.Response;
import java.util.Enumeration;
import java.util.Locale;

/**
 * 四类内存马联合行为靶进程：每 2 秒依次触发 Filter/Servlet/Listener/Valve
 * 并打印各自走向，用于查杀前后对比。
 */
public class AllKindsTarget {

    /** 记录型 FilterChain */
    static class Chain implements FilterChain {
        boolean called = false;

        public void doFilter(ServletRequest req, ServletResponse res) {
            called = true;
        }
    }

    /** 记录写出的响应 */
    static class Resp implements javax.servlet.ServletResponse {
        String written = "";

        public java.io.PrintWriter getWriter() {
            return new java.io.PrintWriter(new java.io.StringWriter()) {
                @Override
                public void write(String s) {
                    written += s;
                }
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
        public void setLocale(Locale l) { }
        public Locale getLocale() { return null; }
        public javax.servlet.ServletOutputStream getOutputStream() { return null; }
    }

    /** 空实现 ServletRequest */
    static class Req implements ServletRequest {
        public Object getAttribute(String n) { return null; }
        public Enumeration<String> getAttributeNames() { return null; }
        public String getCharacterEncoding() { return null; }
        public void setCharacterEncoding(String e) { }
        public int getContentLength() { return -1; }
        public long getContentLengthLong() { return -1; }
        public String getContentType() { return null; }
        public javax.servlet.ServletInputStream getInputStream() { return null; }
        public String getParameter(String n) { return null; }
        public Enumeration<String> getParameterNames() { return null; }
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
        public Locale getLocale() { return null; }
        public Enumeration<Locale> getLocales() { return null; }
        public boolean isSecure() { return false; }
        public javax.servlet.RequestDispatcher getRequestDispatcher(String p) { return null; }
        @Deprecated public String getRealPath(String p) { return null; }
        public int getRemotePort() { return 0; }
        public String getLocalName() { return null; }
        public String getLocalAddr() { return null; }
        public int getLocalPort() { return 0; }
        public javax.servlet.ServletContext getServletContext() { return null; }
        public javax.servlet.AsyncContext startAsync() { return null; }
        public javax.servlet.AsyncContext startAsync(ServletRequest a, ServletResponse b) { return null; }
        public boolean isAsyncStarted() { return false; }
        public boolean isAsyncSupported() { return false; }
        public javax.servlet.AsyncContext getAsyncContext() { return null; }
        public javax.servlet.DispatcherType getDispatcherType() { return null; }
    }

    /** 记录型下游 Valve */
    static class RecordingValve implements Valve {
        boolean called = false;
        private Valve next;

        public Valve getNext() { return next; }
        public void setNext(Valve v) { next = v; }
        public void backgroundProcess() { }
        public boolean isAsyncSupported() { return false; }
        public void invoke(Request req, Response res) { called = true; }
    }

    public static void main(String[] args) throws Exception {
        Class.forName("FakeMemShell");
        Class.forName("FakeServletShell");
        Class.forName("FakeListenerShell");
        Class.forName("FakeValveShell");
        System.out.println("TARGET_READY");
        while (true) {
            // Filter
            try {
                Filter f = (Filter) Class.forName("FakeMemShell").getDeclaredConstructor().newInstance();
                Chain chain = new Chain();
                Resp resp = new Resp();
                f.doFilter(new Req(), resp, chain);
                String out = chain.called ? "CHAIN_OK"
                        : (!resp.written.isEmpty() ? "HACKED_WRITE" : "NOOP");
                System.out.println("FILTER:" + out);
            } catch (Throwable t) {
                System.out.println("FILTER:ERR " + t);
            }
            // Servlet
            try {
                FakeServletShell.mark = "";
                javax.servlet.Servlet s = (javax.servlet.Servlet) Class.forName("FakeServletShell")
                        .getDeclaredConstructor().newInstance();
                s.service(new Req(), new Resp());
                System.out.println("SERVLET:" + (FakeServletShell.mark.isEmpty() ? "NOOP" : FakeServletShell.mark));
            } catch (Throwable t) {
                System.out.println("SERVLET:ERR " + t);
            }
            // Listener
            try {
                FakeListenerShell.mark = "";
                javax.servlet.ServletRequestListener l = (javax.servlet.ServletRequestListener)
                        Class.forName("FakeListenerShell").getDeclaredConstructor().newInstance();
                // ServletRequestEvent 不接受 null source：用动态代理构造空 ServletContext
                javax.servlet.ServletContext ctx = (javax.servlet.ServletContext)
                        java.lang.reflect.Proxy.newProxyInstance(
                                AllKindsTarget.class.getClassLoader(),
                                new Class<?>[]{javax.servlet.ServletContext.class},
                                (proxy, method, margs) -> {
                                    Class<?> rt = method.getReturnType();
                                    if (rt == boolean.class) return false;
                                    if (rt == int.class) return 0;
                                    if (rt == long.class) return 0L;
                                    return null;
                                });
                l.requestInitialized(new ServletRequestEvent(ctx, new Req()));
                System.out.println("LISTENER:" + (FakeListenerShell.mark.isEmpty() ? "NOOP" : FakeListenerShell.mark));
            } catch (Throwable t) {
                System.out.println("LISTENER:ERR " + t);
            }
            // Valve
            try {
                FakeValveShell.mark = "";
                FakeValveShell v = (FakeValveShell) Class.forName("FakeValveShell")
                        .getDeclaredConstructor().newInstance();
                RecordingValve next = new RecordingValve();
                v.setNext(next);
                v.invoke(null, null);
                String out = !FakeValveShell.mark.isEmpty() ? "VALVE_FIRED"
                        : (next.called ? "CHAIN_OK" : "NOOP");
                System.out.println("VALVE:" + out);
            } catch (Throwable t) {
                System.out.println("VALVE:ERR " + t);
            }
            System.out.flush();
            Thread.sleep(2000);
        }
    }
}
