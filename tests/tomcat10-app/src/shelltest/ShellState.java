package shelltest;

import java.util.concurrent.atomic.AtomicInteger;

/** 计数器：四类内存马各自递增，/state 读取后即可判断是否仍在触发。 */
public final class ShellState {
    public static final AtomicInteger FILTER = new AtomicInteger();
    public static final AtomicInteger SERVLET = new AtomicInteger();
    public static final AtomicInteger LISTENER = new AtomicInteger();
    public static final AtomicInteger VALVE = new AtomicInteger();

    private ShellState() {}

    public static String line() {
        return "FILTER=" + FILTER.get()
                + " SERVLET=" + SERVLET.get()
                + " LISTENER=" + LISTENER.get()
                + " VALVE=" + VALVE.get();
    }
}
