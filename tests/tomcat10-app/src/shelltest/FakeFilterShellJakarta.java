package shelltest;

import java.io.IOException;

import jakarta.servlet.Filter;
import jakarta.servlet.FilterChain;
import jakarta.servlet.FilterConfig;
import jakarta.servlet.ServletException;
import jakarta.servlet.ServletRequest;
import jakarta.servlet.ServletResponse;

/** Jakarta 命名空间的 Filter 型内存马样本：计数后放行。 */
public class FakeFilterShellJakarta implements Filter {
    @Override
    public void init(FilterConfig config) {}

    @Override
    public void doFilter(ServletRequest request, ServletResponse response, FilterChain chain)
            throws IOException, ServletException {
        ShellState.FILTER.incrementAndGet();
        chain.doFilter(request, response);
    }

    @Override
    public void destroy() {}
}
