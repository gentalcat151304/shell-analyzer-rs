import javax.servlet.ServletRequestEvent;
import javax.servlet.ServletRequestListener;

/** 模拟 Listener 型内存马：requestInitialized 方法体是恶意逻辑占位。 */
public class FakeListenerShell implements ServletRequestListener {

    public static volatile String mark = "";

    @Override
    public void requestInitialized(ServletRequestEvent sre) {
        mark = "LISTENER_FIRED";
    }

    @Override
    public void requestDestroyed(ServletRequestEvent sre) {
    }
}
