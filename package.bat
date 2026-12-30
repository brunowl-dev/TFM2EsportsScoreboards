@echo off
rem Monta em dist\tfm2_esports_scoreboards\ a pasta para publicar no Workshop. Rodar depois do install.bat.
rem Nao publicar a pasta instalada no jogo: ela tem os placares pessoais (user_*).
setlocal
cd /d "%~dp0"
set SRC=mod\tfm2_esports_scoreboards
set DEST=dist\tfm2_esports_scoreboards
rem O uploader grava o id do item aqui; sem ele, a proxima publicacao criaria outro item.
if exist "%DEST%\mod.workshop_id" copy /y "%DEST%\mod.workshop_id" "%SRC%\" >nul
if exist "%DEST%" rmdir /s /q "%DEST%"
mkdir "%DEST%\aseprite_resources\ui" || exit /b 1
copy /y "%SRC%\target\release\tfm2_esports_scoreboards.dll" "%DEST%\" >nul || exit /b 1
for %%f in (mod.mod_info TFM2ScoreboardPicker.exe preview.png) do copy /y "%SRC%\%%f" "%DEST%\" >nul || exit /b 1
if exist "%SRC%\mod.workshop_id" copy /y "%SRC%\mod.workshop_id" "%DEST%\" >nul
for %%n in (bars bars_plain glow icons logos logos_hd symbols_hd team_logos_white monsters notices brands sponsors sponsors_hd) do copy /y "%SRC%\aseprite_resources\ui\%%n#*" "%DEST%\aseprite_resources\ui\" >nul || exit /b 1
xcopy /e /i /q /y "%SRC%\font" "%DEST%\font" >nul || exit /b 1
echo Pronto: "%~dp0%DEST%"
