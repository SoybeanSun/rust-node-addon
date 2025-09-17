process.env.NODE_OPTIONS = '--icu-data-dir=node_modules/full-icu';
const { app, BrowserWindow, ipcMain } = require('electron');

// 终极解决方案：绕过控制台编码问题
const fs = require('fs');
const path = require('path');
const logFile = path.join(__dirname, 'app.log');

function log(...args) {
  const content = args.map(arg =>
    typeof arg === 'string' ? arg : JSON.stringify(arg)
  ).join(' ') + '\n';

  fs.appendFileSync(logFile, content, 'utf8');
}
const { uIOhook } = require('uiohook\-napi');
const obj = require('./package-template.win32-x64-msvc.node')

function sleep(time) {
  return new Promise(resolve => {
    setTimeout(resolve, time);
  });
}

function createWindow () {
  console.log('-----------------')
  const win = new BrowserWindow({
    width: 800,
    height: 600,
    webPreferences: {
      nodeIntegration: true,
      contextIsolation: false
    }
  });

  win.loadFile('./src/renderer/index.html');
//   win.openDevTools({mode:'detach'})
}

app.whenReady().then(createWindow);

app.on('window-all-closed', () => {
  if (process.platform !== 'darwin') {
    app.quit();
  }
});

app.on('activate', () => {
  if (BrowserWindow.getAllWindows().length === 0) {
    createWindow();
  }
});
ipcMain.on('ipc-select-on', async (event, arg) => {
  const selectionWin = new BrowserWindow({
    width: 500,
    height: 40,
    resizable: false,
    frame: false,
    show: false,
    draggable: false,
    webPreferences: {
      nodeIntegration: true,
      contextIsolation: false
    }
  });

  selectionWin.loadFile('./src/renderer/selection.html');

  console.log('begin');
  const { screen } = require('electron');

  // 获取鼠标所在屏幕的缩放因子
  const display = screen.getDisplayNearestPoint({ x: 0, y: 0 });
  const scaleFactor = display.scaleFactor;
  console.log('scale', scaleFactor);
  console.log('中文')
  console.log('obj---',obj)
  obj.getSelectedText();// 初始化
  let start = {
    x: 0,
    y: 0
  }
  uIOhook.on('mouseup', (e) =>{
    // console.log('end',e);
    const [x, y] = selectionWin.getPosition();
    const [width, height] = selectionWin.getSize();
    if (e.x < x || e.x > x + width || e.y < y || e.y > y + height) {
      selectionWin.hide();
    }
    if(start.x === e.x && start.y === e.y){
      return;
    }
    const text = obj.getSelectedText();
    console.log('win title',obj.getForegroundWindowInfo());

    if(text) {
      console.log('selected text:', text);
      log(text);
      selectionWin.showInactive();
      selectionWin.setPosition(Math.floor(e.x/scaleFactor), Math.floor(e.y/scaleFactor) - 58)
      selectionWin.setAlwaysOnTop(true);
    }
  });

  uIOhook.on('mousedown', (e) =>{
    start = {
      x: e.x,
      y: e.y
    }
  });

  uIOhook.start();
});

ipcMain.on('ipc-select-off', (event, arg) => {
  //关闭监听
  uIOhook.stop();
});
