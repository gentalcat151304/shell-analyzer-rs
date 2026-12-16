import org.apache.catalina.Valve;
import org.apache.catalina.connector.Request;
import org.apache.catalina.connector.Response;

/** 模拟 Valve 型内存马：invoke 不调用 getNext（截断管道），方法体是恶意逻辑占位。 */
public class FakeValveShell implements Valve {

    public static volatile String mark = "";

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
    public void backgroundProcess() {
    }

    @Override
    public boolean isAsyncSupported() {
        return false;
    }

    @Override
    public void invoke(Request request, Response response) {
        // 内存马行为占位：不调用下一节（管道被截断）
        mark = "VALVE_FIRED";
    }
}
