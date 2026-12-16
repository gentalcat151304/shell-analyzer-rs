import java.lang.instrument.ClassFileTransformer;
import java.security.ProtectionDomain;

/**
 * 注入型内存马样本：实现 ClassFileTransformer，transform 返回改写后的字节。
 * 查杀后 transform 应被改写为直接 return null（不再改写任何类）。
 */
public class FakeAgentShell implements ClassFileTransformer {
    @Override
    public byte[] transform(ClassLoader loader, String className, Class<?> classBeingRedefined,
                            ProtectionDomain protectionDomain, byte[] classfileBuffer) {
        return new byte[] {1, 2, 3};
    }
}
