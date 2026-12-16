package com.n1ar4.agent.transform;

import java.lang.instrument.ClassFileTransformer;
import java.security.ProtectionDomain;

/**
 * dump 采集器：retransform 目标类时截获其 class 字节码，返回 null 不改变类本身。
 */
public class DumpTransformer implements ClassFileTransformer {

    private final String target;

    /** 捕获到的字节码；transform 未命中时为 null */
    public volatile byte[] data;

    public DumpTransformer(String target) {
        this.target = target;
    }

    @Override
    public byte[] transform(ClassLoader loader,
                            String className,
                            Class<?> classBeingRedefined,
                            ProtectionDomain protectionDomain,
                            byte[] classfileBuffer) {
        String dotName = className.replace('/', '.');
        if (dotName.equals(target) && data == null) {
            byte[] copy = new byte[classfileBuffer.length];
            System.arraycopy(classfileBuffer, 0, copy, 0, classfileBuffer.length);
            data = copy;
        }
        return null;
    }
}
