@echo off
rem Self-test for the agent's Json parser (agent\test\**\*.java).
rem Run agent\build.cmd first: this script compiles tests against build\classes and runs them.
rem JDK 8 home resolution mirrors build.cmd: SA_JDK8 env var, then JAVA_HOME when it is a JDK 8.
setlocal
set "JDK8=%SA_JDK8%"
if not defined JDK8 if exist "%JAVA_HOME%\lib\tools.jar" set "JDK8=%JAVA_HOME%"
if not defined JDK8 (
    echo TEST_FAILED: set SA_JDK8 to a JDK 8 home, or point JAVA_HOME at a JDK 8
    exit /b 1
)
set TOUT=%~dp0build\test-classes
rd /s /q "%TOUT%" 2>nul
mkdir "%TOUT%" >nul 2>&1
pushd "%~dp0"
"%JDK8%\bin\javac.exe" -encoding UTF-8 -cp build\classes -d "%TOUT%" test\com\n1ar4\agent\core\JsonTest.java
if errorlevel 1 goto :err
"%JDK8%\bin\java.exe" -cp "%TOUT%;build\classes" com.n1ar4.agent.core.JsonTest
if errorlevel 1 goto :err
popd
echo TEST_OK
exit /b 0

:err
popd
echo TEST_FAILED
exit /b 1
