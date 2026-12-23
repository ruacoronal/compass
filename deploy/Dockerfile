# `compass-server` statik ikilidir; imaj yalnizca onu icerir.
FROM alpine:3
COPY compass-server /usr/local/bin/compass-server
RUN adduser -D -u 1000 compass && mkdir -p /data /srv/files && chown compass /data /srv/files
USER compass
ENV COMPASS_DATA=/data
VOLUME ["/data", "/srv/files"]
EXPOSE 7860
CMD ["compass-server", "serve", "--root", "/srv/files"]
