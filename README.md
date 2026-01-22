验证 rust workspace 能在docker中单独运行其中一个member 

- common_type 定义了服务端和网页需要的请求和响应结构体 
- other_member 是一个不需要打包的member, 但是需要复制到docker中.  
- 进入my_wasm_web 目录下 用pnpm打包my_wasm_web,  把dist放到my_axum_api/static/ 目录下 
- 进入my_axum_api 目录下 用cargo build --release 生成了 axum_api, 复制axum_api到`/app`


结果: 成功.

![](./image.png)

```
 curl --location --request POST 'http://localhost:3000/api/process' \
--header 'User-Agent: Apifox/1.0.0 (https://apifox.com)' \
--header 'Content-Type: application/json' \
--header 'Accept: */*' \
--header 'Host: localhost:3000' \
--header 'Connection: keep-alive' \
--data-raw '{
    "name": "hello",
    "value": 3232
}'
{"status":"success","message":"Received request: hello with value 3232","data":{"processed_value":6464,"received_name":"hello","received_value":3232}}% 

```
