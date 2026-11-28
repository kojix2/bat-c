@echo off
setlocal
cd /d "%~dp0" || exit /b 1

REM Compile the C test file using cl.exe, linking necessary Windows libraries
cl test_pretty_print.c ^
    /Fo..\target\debug\test_pretty_print.obj ^
    /link ^
    /LIBPATH:..\target\debug ^
    bat_c.lib ^
    OneCore.lib ^
    Shell32.lib ^
    ntdll.lib ^
    ws2_32.lib ^
    bcrypt.lib ^
    secur32.lib ^
    Shlwapi.lib ^
    Userenv.lib ^
    ucrt.lib ^
    OleAut32.lib ^
    Propsys.lib ^
    RuntimeObject.lib ^
    /NODEFAULTLIB:libucrt.lib ^
    /NODEFAULTLIB:MSVCRT ^
    /out:..\target\debug\test_pretty_print.exe

if errorlevel 1 exit /b 1

..\target\debug\test_pretty_print.exe
exit /b %errorlevel%
