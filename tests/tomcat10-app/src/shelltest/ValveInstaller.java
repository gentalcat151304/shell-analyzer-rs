package shelltest;

import java.lang.reflect.Field;

import jakarta.servlet.ServletContextEvent;
import jakarta.servlet.ServletContextListener;
import org.apache.catalina.core.StandardContext;

/**
 * 把 Valve 型样本装进 context pipeline。
 * ServletContextEvent 暴露的是 ApplicationContextFacade，需要经其私有字段
 * context -> ApplicationContext.context 取出 StandardContext。
 */
public class ValveInstaller implements ServletContextListener {
    @Override
    public void contextInitialized(ServletContextEvent event) {
        try {
            Object facade = event.getServletContext();
            Field facadeContext = facade.getClass().getDeclaredField("context");
            facadeContext.setAccessible(true);
            Object appContext = facadeContext.get(facade);
            Field appContextField = appContext.getClass().getDeclaredField("context");
            appContextField.setAccessible(true);
            StandardContext context = (StandardContext) appContextField.get(appContext);
            context.getPipeline().addValve(new FakeValveShellJakarta());
        } catch (ReflectiveOperationException e) {
            throw new IllegalStateException("install valve failed", e);
        }
    }

    @Override
    public void contextDestroyed(ServletContextEvent event) {}
}
