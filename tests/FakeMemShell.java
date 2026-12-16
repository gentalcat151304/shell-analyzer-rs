import javax.servlet.*;
import java.io.IOException;

/**
 * 模拟内存马：实现 javax.servlet.Filter，doFilter 带恶意行为占位。
 * 查杀后 doFilter 应变为放行 chain.doFilter + return。
 */
public class FakeMemShell implements Filter {

    @Override
    public void doFilter(ServletRequest request, ServletResponse response, FilterChain chain)
            throws IOException, ServletException {
        // 模拟恶意逻辑：写回标记字符
        response.getWriter().write("HACKED");
    }

    @Override
    public void init(FilterConfig filterConfig) {
    }

    @Override
    public void destroy() {
    }
}
