import jakarta.servlet.*;
import java.io.IOException;

/** 模拟 jakarta 命名空间的内存马（Tomcat 10+） */
public class FakeMemShellJakarta implements Filter {
    @Override
    public void doFilter(ServletRequest request, ServletResponse response, FilterChain chain)
            throws IOException, ServletException {
        response.getWriter().write("HACKED");
    }
    @Override
    public void init(FilterConfig filterConfig) { }
    @Override
    public void destroy() { }
}
