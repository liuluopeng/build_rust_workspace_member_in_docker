FROM rust:1.92.0 AS builder

# 安装Node.js、pnpm和wasm-pack
RUN apt-get update && apt-get install -y curl && \
    curl -fsSL https://deb.nodesource.com/setup_20.x | bash - && \
    apt-get install -y nodejs && \
    npm install -g pnpm && \
    curl -fsSL https://rustwasm.github.io/wasm-pack/installer/init.sh | sh

# 加速 
RUN  echo "[source.crates-io]\n\ 
    replace-with = 'rsproxy-sparse'\n\
    [source.rsproxy]\n\
    registry = \"https://rsproxy.cn/crates.io-index\"\n\
    [source.rsproxy-sparse]\n\ 
    registry = \"sparse+https://rsproxy.cn/index/\"\n\ 
    [registries.rsproxy]\n\ 
    index = \"https://rsproxy.cn/crates.io-index\"\n\ 
    [net]\n\
    git-fetch-with-cli = true\n" >> $CARGO_HOME/config.toml

# 创建并进入/app目录
WORKDIR /app

# 添加
# ADD . . 
ADD ./my_axum_api /app/my_axum_api
ADD ./common_type /app/common_type
ADD ./my_wasm_web /app/my_wasm_web
ADD ./other_member /app/other_member
ADD ./Cargo.toml /app/Cargo.toml



# 构建前端
WORKDIR /app/my_wasm_web
RUN CI=true pnpm install --no-frozen-lockfile && CI=true pnpm build

# 复制前端构建产物到后端静态目录
RUN mkdir -p /app/my_axum_api/static && cp -r dist/* /app/my_axum_api/static/

# 构建后端
WORKDIR /app/my_axum_api
RUN cargo build --release 

# 最终阶段
FROM debian:stable-slim

# 创建/app目录
WORKDIR /app

# 从builder阶段复制构建产物
COPY --from=builder /app/target/release/axum_api /app/axum_api

# 复制静态文件
COPY --from=builder /app/my_axum_api/static /app/static

# 暴露端口
EXPOSE 3000

# 设置启动命令
CMD ["./axum_api"]

