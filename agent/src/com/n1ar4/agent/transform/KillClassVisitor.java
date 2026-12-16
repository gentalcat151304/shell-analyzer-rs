package com.n1ar4.agent.transform;

import com.n1ar4.agent.core.ClassKind;
import org.objectweb.asm.ClassVisitor;
import org.objectweb.asm.MethodVisitor;

import static org.objectweb.asm.Opcodes.ACONST_NULL;
import static org.objectweb.asm.Opcodes.ALOAD;
import static org.objectweb.asm.Opcodes.ARETURN;
import static org.objectweb.asm.Opcodes.INVOKEINTERFACE;
import static org.objectweb.asm.Opcodes.INVOKEVIRTUAL;
import static org.objectweb.asm.Opcodes.RETURN;

/**
 * 四类内存马的定点改写（字节码序列与原版逐条一致）：
 * <ul>
 *   <li>Filter：doFilter 改为直接放行 {@code chain.doFilter(req, resp); return;}</li>
 *   <li>Servlet：service/doGet/doPost/doHead/doPut/doDelete/doTrace/doOptions 方法体清空</li>
 *   <li>Listener：requestInitialized/requestDestroyed 方法体清空</li>
 *   <li>Valve：invoke 改为透传 {@code getNext().invoke(req, resp); return;}</li>
 * </ul>
 * 兼容 javax.servlet 与 jakarta.servlet（Tomcat 10+）两套描述符命名空间；
 * 命名空间按目标方法描述符自动判定，FilterChain 调用点跟随同一命名空间。
 */
public class KillClassVisitor extends ClassVisitor {

    private static final String NS_JAVAX = "javax/servlet";
    private static final String NS_JAKARTA = "jakarta/servlet";

    private final ClassKind kind;
    private String owner;

    public KillClassVisitor(int api, ClassVisitor classVisitor, ClassKind kind) {
        super(api, classVisitor);
        this.kind = kind;
    }

    @Override
    public void visit(int version, int access, String name,
                      String signature, String superName, String[] interfaces) {
        // 原版对 "." 做了防御性替换；visit 回调里本就是 "/" 分隔
        this.owner = name.replace(".", "/");
        super.visit(version, access, name, signature, superName, interfaces);
    }

    @Override
    public MethodVisitor visitMethod(int access, String name, String descriptor,
                                     String signature, String[] exceptions) {
        MethodVisitor mv = super.visitMethod(access, name, descriptor, signature, exceptions);
        if (mv == null) {
            return null;
        }
        String ns = descriptor.contains(NS_JAKARTA) ? NS_JAKARTA : NS_JAVAX;
        switch (kind) {
            case FILTER:
                return rewriteFilter(mv, name, descriptor, ns);
            case SERVLET:
                return rewriteServlet(mv, name, descriptor, ns);
            case LISTENER:
                return rewriteListener(mv, name, descriptor, ns);
            case VALVE:
                return rewriteValve(mv, name, descriptor);
            case TRANSFORMER:
                return rewriteTransformer(mv, name, descriptor);
            default:
                return mv;
        }
    }

    private MethodVisitor rewriteFilter(MethodVisitor mv, String name, String descriptor, String ns) {
        // javax.servlet.Filter / jakarta.servlet.Filter 原生签名
        if ("doFilter".equals(name) && descriptor.equals(
                "(L" + ns + "/ServletRequest;L" + ns + "/ServletResponse;L" + ns + "/FilterChain;)V")) {
            return passThroughBody(mv, ns);
        }
        // HttpServlet 子类变体签名
        if ("doFilter".equals(name) && descriptor.equals(
                "(L" + ns + "/http/HttpServletRequest;L" + ns + "/http/HttpServletResponse;L"
                        + ns + "/FilterChain;)V")) {
            return passThroughBody(mv, ns);
        }
        return mv;
    }

    /** doFilter 放行体：chain.doFilter(req, resp); return; */
    private MethodVisitor passThroughBody(MethodVisitor mv, String ns) {
        mv.visitCode();
        mv.visitVarInsn(ALOAD, 3);
        mv.visitVarInsn(ALOAD, 1);
        mv.visitVarInsn(ALOAD, 2);
        mv.visitMethodInsn(INVOKEINTERFACE, ns + "/FilterChain", "doFilter",
                "(L" + ns + "/ServletRequest;L" + ns + "/ServletResponse;)V", true);
        mv.visitInsn(RETURN);
        mv.visitMaxs(3, 4);
        mv.visitEnd();
        return mv;
    }

    private MethodVisitor rewriteServlet(MethodVisitor mv, String name, String descriptor, String ns) {
        if ("service".equals(name) && descriptor.equals(
                "(L" + ns + "/ServletRequest;L" + ns + "/ServletResponse;)V")) {
            return emptyBody(mv, 0, 3);
        }
        boolean isDoMethod = "doGet".equals(name) || "doPost".equals(name)
                || "doDelete".equals(name) || "doHead".equals(name)
                || "doOptions".equals(name) || "doPut".equals(name)
                || "doTrace".equals(name);
        if (isDoMethod && descriptor.equals(
                "(L" + ns + "/http/HttpServletRequest;L" + ns + "/http/HttpServletResponse;)V")) {
            return emptyBody(mv, 0, 3);
        }
        return mv;
    }

    private MethodVisitor rewriteListener(MethodVisitor mv, String name, String descriptor, String ns) {
        if (("requestInitialized".equals(name) || "requestDestroyed".equals(name))
                && descriptor.equals("(L" + ns + "/ServletRequestEvent;)V")) {
            return emptyBody(mv, 0, 2);
        }
        return mv;
    }

    private MethodVisitor rewriteValve(MethodVisitor mv, String name, String descriptor) {
        if ("invoke".equals(name) && descriptor.equals(
                "(Lorg/apache/catalina/connector/Request;"
                        + "Lorg/apache/catalina/connector/Response;)V")) {
            mv.visitCode();
            mv.visitVarInsn(ALOAD, 0);
            mv.visitMethodInsn(INVOKEVIRTUAL, owner, "getNext",
                    "()Lorg/apache/catalina/Valve;", false);
            mv.visitVarInsn(ALOAD, 1);
            mv.visitVarInsn(ALOAD, 2);
            mv.visitMethodInsn(INVOKEINTERFACE, "org/apache/catalina/Valve", "invoke",
                    "(Lorg/apache/catalina/connector/Request;"
                            + "Lorg/apache/catalina/connector/Response;)V", true);
            mv.visitInsn(RETURN);
            mv.visitMaxs(3, 3);
            mv.visitEnd();
            return mv;
        }
        return mv;
    }

    /**
     * 注入型（ClassFileTransformer）：transform 是唯一注入入口，改写为直接 return null，
     * 即「不做任何字节码改写」。两个重载的局部变量数分别为 6 与 7。
     */
    private MethodVisitor rewriteTransformer(MethodVisitor mv, String name, String descriptor) {
        if (!"transform".equals(name)) {
            return mv;
        }
        int maxLocals;
        if (descriptor.equals("(Ljava/lang/ClassLoader;Ljava/lang/String;Ljava/lang/Class;"
                + "Ljava/security/ProtectionDomain;[B)[B")) {
            maxLocals = 6;
        } else if (descriptor.equals("(Ljava/lang/Module;Ljava/lang/ClassLoader;Ljava/lang/String;"
                + "Ljava/lang/Class;Ljava/security/ProtectionDomain;[B)[B")) {
            maxLocals = 7;
        } else {
            return mv;
        }
        mv.visitCode();
        mv.visitInsn(ACONST_NULL);
        mv.visitInsn(ARETURN);
        mv.visitMaxs(1, maxLocals);
        mv.visitEnd();
        return mv;
    }

    private static MethodVisitor emptyBody(MethodVisitor mv, int maxStack, int maxLocals) {
        mv.visitCode();
        mv.visitInsn(RETURN);
        mv.visitMaxs(maxStack, maxLocals);
        mv.visitEnd();
        return mv;
    }
}
