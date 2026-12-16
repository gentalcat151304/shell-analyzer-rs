package com.n1ar4.agent.transform;

import com.n1ar4.agent.core.ClassKind;
import org.objectweb.asm.ClassReader;
import org.objectweb.asm.ClassWriter;
import org.objectweb.asm.Opcodes;

import java.lang.instrument.ClassFileTransformer;
import java.security.ProtectionDomain;

/**
 * 查杀改写器：按内存马类型对目标类方法体做定点重写。
 * 未命中目标类时返回 null（不动类）；改写异常时记录 error 并返回 null。
 */
public class KillTransformer implements ClassFileTransformer {

    private final ClassKind kind;
    private final String target;

    /** 是否成功产出改写后的字节码 */
    public volatile boolean transformed;
    public volatile String error;

    public KillTransformer(ClassKind kind, String target) {
        this.kind = kind;
        this.target = target;
    }

    @Override
    public byte[] transform(ClassLoader loader,
                            String className,
                            Class<?> classBeingRedefined,
                            ProtectionDomain protectionDomain,
                            byte[] classfileBuffer) {
        String dotName = className.replace('/', '.');
        if (!dotName.equals(target)) {
            return null;
        }
        try {
            ClassReader cr = new ClassReader(classfileBuffer);
            ClassWriter cw = new ClassWriter(ClassWriter.COMPUTE_FRAMES);
            int api = Opcodes.ASM9;
            KillClassVisitor cv = new KillClassVisitor(api, cw, kind);
            int options = ClassReader.SKIP_DEBUG | ClassReader.SKIP_FRAMES;
            cr.accept(cv, options);
            byte[] rewritten = cw.toByteArray();
            transformed = true;
            return rewritten;
        } catch (Throwable t) {
            error = t.toString();
            return null;
        }
    }
}
