package shelltest;

import org.apache.catalina.Context;
import org.apache.catalina.core.StandardContext;
import org.apache.catalina.startup.Tomcat;
import org.apache.tomcat.util.descriptor.web.FilterDef;
import org.apache.tomcat.util.descriptor.web.FilterMap;

/**
 * 内嵌 Tomcat 验证程序：与 Spring Boot 内嵌 Tomcat 使用同一套 tomcat-embed-core，
 * 并按同样的方式程序化注册四类组件（FilterDef/FilterMap、Tomcat.addServlet、
 * addApplicationEventListener、Pipeline.addValve）。
 */
public final class EmbeddedDemo {

    private EmbeddedDemo() {}

    public static void main(String[] args) throws Exception {
        int port = args.length > 0 ? Integer.parseInt(args[0]) : 18081;
        String baseDir = args.length > 1 ? args[1] : "embed-work";

        Tomcat tomcat = new Tomcat();
        tomcat.setBaseDir(baseDir);
        tomcat.setPort(port);
        tomcat.getConnector();

        Context ctx = tomcat.addContext("", null);

        FilterDef filterDef = new FilterDef();
        filterDef.setFilterName("mem");
        filterDef.setFilter(new FakeFilterShellJakarta());
        ctx.addFilterDef(filterDef);

        FilterMap filterMap = new FilterMap();
        filterMap.setFilterName("mem");
        filterMap.addURLPattern("/*");
        ctx.addFilterMap(filterMap);

        Tomcat.addServlet(ctx, "shell", new FakeServletShellJakarta());
        ctx.addServletMappingDecoded("/shell", "shell");
        Tomcat.addServlet(ctx, "state", new StateServlet());
        ctx.addServletMappingDecoded("/state", "state");

        // 请求事件监听器只能挂到 StandardContext 上（Context 接口未暴露该方法）
        ((StandardContext) ctx).addApplicationEventListener(new FakeListenerShellJakarta());
        ctx.getPipeline().addValve(new FakeValveShellJakarta());

        tomcat.start();
        System.out.println("EMBED_READY " + port);
        tomcat.getServer().await();
    }
}
