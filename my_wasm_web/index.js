import { greet, call_api } from './pkg';

// greet('World');

// 测试API调用
async function testApi() {
    try {
        const result = await call_api('Test', 42);
        console.log('API Response:', result);
        greet(`API Call Success: ${result}`);
    } catch (error) {
        console.error('API Call Error:', error);
        greet(`API Call Failed: ${error}`);
    }
}

// 调用测试函数
testApi();
