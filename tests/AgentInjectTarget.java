/**
 * 行为靶进程：周期调用 FakeAgentShell.transform，打印返回值走向。
 * 查杀前 BYTES(3)（仍在改写），查杀后 NULL（已停用）。
 */
public final class AgentInjectTarget {
    public static void main(String[] args) throws Exception {
        FakeAgentShell shell = new FakeAgentShell();
        byte[] input = new byte[0];
        while (true) {
            byte[] out = shell.transform(null, "com/example/Demo", null, null, input);
            System.out.println("TRANSFORM:" + (out == null ? "NULL" : "BYTES(" + out.length + ")"));
            Thread.sleep(2000);
        }
    }
}
