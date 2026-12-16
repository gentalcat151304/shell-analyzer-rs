package shelltest;

import java.io.IOException;

import jakarta.servlet.ServletException;
import org.apache.catalina.Valve;
import org.apache.catalina.connector.Request;
import org.apache.catalina.connector.Response;

/** Jakarta 命名空间的 Valve 型内存马样本（Tomcat 10.1）：计数后透传。 */
public class FakeValveShellJakarta implements Valve {
    private Valve next;

    @Override
    public Valve getNext() {
        return next;
    }

    @Override
    public void setNext(Valve valve) {
        this.next = valve;
    }

    @Override
    public void invoke(Request request, Response response) throws IOException, ServletException {
        ShellState.VALVE.incrementAndGet();
        Valve target = getNext();
        if (target != null) {
            target.invoke(request, response);
        }
    }

    @Override
    public void backgroundProcess() {}

    @Override
    public boolean isAsyncSupported() {
        return true;
    }
}
