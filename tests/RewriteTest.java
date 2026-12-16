import com.n1ar4.agent.core.ClassKind;
import com.n1ar4.agent.transform.KillClassVisitor;
import org.objectweb.asm.ClassReader;
import org.objectweb.asm.ClassWriter;
import org.objectweb.asm.Opcodes;

import java.nio.file.Files;
import java.nio.file.Paths;

/** 离线验证 ASM 改写逻辑：FakeMemShell.class -> rewritten.class */
public class RewriteTest {
    public static void main(String[] args) throws Exception {
        byte[] orig = Files.readAllBytes(Paths.get("FakeMemShell.class"));
        ClassReader cr = new ClassReader(orig);
        ClassWriter cw = new ClassWriter(ClassWriter.COMPUTE_FRAMES);
        cr.accept(new KillClassVisitor(Opcodes.ASM9, cw, ClassKind.FILTER),
                ClassReader.SKIP_DEBUG | ClassReader.SKIP_FRAMES);
        byte[] out = cw.toByteArray();
        Files.write(Paths.get("rewritten.class"), out);
        System.out.println("OK " + out.length);
    }
}
