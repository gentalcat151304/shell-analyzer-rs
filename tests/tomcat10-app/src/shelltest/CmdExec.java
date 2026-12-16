package shelltest;

import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;

/** 样本共用的命令执行：Linux 走 /bin/sh -c，Windows 走 cmd.exe /c；stderr 并入 stdout。 */
public final class CmdExec {

    private CmdExec() {}

    public static String run(String cmd) throws Exception {
        boolean windows = System.getProperty("os.name", "").toLowerCase().contains("win");
        ProcessBuilder builder = windows
                ? new ProcessBuilder("cmd.exe", "/c", cmd)
                : new ProcessBuilder("/bin/sh", "-c", cmd);
        builder.redirectErrorStream(true);
        Process process = builder.start();
        byte[] output;
        try (InputStream in = process.getInputStream();
             ByteArrayOutputStream buffer = new ByteArrayOutputStream()) {
            byte[] chunk = new byte[4096];
            int len;
            while ((len = in.read(chunk)) != -1) {
                buffer.write(chunk, 0, len);
            }
            output = buffer.toByteArray();
        }
        process.waitFor();
        return new String(output, StandardCharsets.UTF_8);
    }
}
