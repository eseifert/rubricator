# syntax=docker/dockerfile:1
# A sample that tries the corners of Dockerfiles.
ARG VERSION=1.0
FROM debian:bookworm-slim AS build
LABEL maintainer="someone" version="${VERSION}"
ENV PATH=/opt/bin:$PATH \
    LANG=C.UTF-8
WORKDIR /src
COPY --chown=1000:1000 . .
ADD https://example.org/file.tar.gz /tmp/
RUN apt-get update \
    && apt-get install -y --no-install-recommends curl ca-certificates \
    && rm -rf /var/lib/apt/lists/*
RUN ["sh", "-c", "echo $HOME"]
SHELL ["/bin/bash", "-o", "pipefail", "-c"]
USER 1000:1000
EXPOSE 8080/tcp
VOLUME ["/data"]
HEALTHCHECK --interval=30s CMD curl -f http://localhost/ || exit 1
ONBUILD RUN make
ENTRYPOINT ["/opt/bin/app", "--flag"]
CMD ["serve"]
STOPSIGNAL SIGTERM
