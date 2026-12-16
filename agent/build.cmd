@echo off
rem Build script for shell-analyzer agent: JDK 8 javac + jar, asm vendored in lib\
rem JDK 8 home resolution: SA_JDK8 env var first, then JAVA_HOME when it is a JDK 8.
rem The agent must stay Java 8 bytecode, so the resolved home must have lib\tools.jar.
setlocal
set "JDK8=%SA_JDK8%"
if not defined JDK8 if exist "%JAVA_HOME%\lib\tools.jar" set "JDK8=%JAVA_HOME%"
if not defined JDK8 (
    echo BUILD_FAILED: set SA_JDK8 to a JDK 8 home, or point JAVA_HOME at a JDK 8
    exit /b 1
)
if not exist "%JDK8%\bin\javac.exe" (
    echo BUILD_FAILED: %JDK8% is not a JDK home - missing bin\javac.exe
    exit /b 1
)
if not exist "%JDK8%\lib\tools.jar" (
    echo BUILD_FAILED: %JDK8% is not a JDK 8 home - missing lib\tools.jar
    exit /b 1
)
set ASM=%~dp0lib\asm-9.11.1.jar
set OUT=%~dp0build\classes
set ASSETS=%~dp0..\assets
pushd "%~dp0"

rd /s /q "%OUT%" 2>nul
mkdir "%OUT%" >nul 2>&1
if not exist "%ASSETS%" mkdir "%ASSETS%"

"%JDK8%\bin\javac.exe" -encoding UTF-8 -cp "%ASM%" -d "%OUT%" src\com\n1ar4\agent\*.java src\com\n1ar4\agent\core\*.java src\com\n1ar4\agent\transform\*.java
if errorlevel 1 goto :err

rem Loader is reflection-only (attach API resolved at runtime), no tools.jar needed here.
rem Output to the same tree so one jar command carries agent + loader.
"%JDK8%\bin\javac.exe" -encoding UTF-8 -d "%OUT%" src\com\n1ar4\loader\Loader.java
if errorlevel 1 goto :err

rem merge asm into a fat jar: the agent must carry its own asm at attach time
set MERGE=%~dp0build\merge
rd /s /q "%MERGE%" 2>nul
mkdir "%MERGE%" >nul 2>&1
pushd "%MERGE%"
"%JDK8%\bin\jar.exe" xf "%ASM%"
popd
rd /s /q "%MERGE%\META-INF" 2>nul
del /q "%MERGE%\module-info.class" 2>nul

"%JDK8%\bin\jar.exe" cfm "%ASSETS%\agent.jar" "%~dp0manifest.mf" -C "%OUT%" . -C "%MERGE%" .
if errorlevel 1 goto :err

copy /y "%OUT%\com\n1ar4\loader\Loader.class" "%ASSETS%\Loader.class" >nul
if errorlevel 1 goto :err

echo BUILD_OK
popd
exit /b 0

:err
popd
echo BUILD_FAILED
exit /b 1
