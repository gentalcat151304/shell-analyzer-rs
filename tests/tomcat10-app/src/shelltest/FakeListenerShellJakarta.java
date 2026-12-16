package shelltest;

import jakarta.servlet.ServletRequestEvent;
import jakarta.servlet.ServletRequestListener;

/** Jakarta 命名空间的 Listener 型内存马样本：每个请求计数。 */
public class FakeListenerShellJakarta implements ServletRequestListener {
    @Override
    public void requestInitialized(ServletRequestEvent event) {
        ShellState.LISTENER.incrementAndGet();
    }

    @Override
    public void requestDestroyed(ServletRequestEvent event) {}
}
