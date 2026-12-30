@echo off
rem Compila o seletor com o compilador C# que ja vem no Windows (.NET Framework 4).
setlocal
set CSC=%WINDIR%\Microsoft.NET\Framework64\v4.0.30319\csc.exe
if not exist "%CSC%" (
  echo Nao encontrei o csc.exe do .NET Framework 4.
  exit /b 1
)
cd /d "%~dp0"
"%CSC%" /nologo /target:winexe /optimize+ /codepage:65001 ^
  /out:..\mod\tfm2_esports_scoreboards\TFM2ScoreboardPicker.exe ^
  /resource:..\mod\tfm2_esports_scoreboards\src\themes.tsv,themes.tsv ^
  /r:System.dll /r:System.Core.dll /r:System.Drawing.dll /r:System.Windows.Forms.dll ^
  TFM2ScoreboardPicker.cs CustomTheme.cs TeamColors.cs WhiteTeams.cs Customize.cs Art.cs || exit /b 1
