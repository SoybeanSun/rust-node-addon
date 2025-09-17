const { ipcRenderer } = require('electron');

document.getElementById('selectOn').addEventListener('click', () => {
  ipcRenderer.send('ipc-select-on', 'selectOn');
});

document.getElementById('selectOff').addEventListener('click', () => {
  ipcRenderer.send('ipc-select-off', 'selectOff');
});