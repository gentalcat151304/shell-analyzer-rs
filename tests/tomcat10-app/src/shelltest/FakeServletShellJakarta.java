package shelltest;

import java.io.IOException;

import jakarta.servlet.http.HttpServlet;
import jakarta.servlet.http.HttpServletRequest;
import jakarta.servlet.http.HttpServletResponse;

/** Jakarta 命名空间的 Servlet 型内存马样本：/shell 返回标记并计数。 */
public class FakeServletShellJakarta extends HttpServlet {
    @Override
    protected void doGet(HttpServletRequest req, HttpServletResponse resp) throws IOException {
        ShellState.SERVLET.incrementAndGet();
        resp.setContentType("text/plain;charset=utf-8");
        resp.getWriter().write("SHELL_OK\n");
    }
}
