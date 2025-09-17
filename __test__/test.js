// 导入 Rust 编译的模块
const obj = require('./package-template.win32-x64-msvc.node');

// 调用同步函数
setTimeout(()=>{
    console.log('输出：',obj.getSelectedText()); // 输出：101
},5000)

