// Native field inventory. Prefixes encode booleans, numbers and structured values.
// Nested options reference another table, never a flattened server string.
export const nativeTypes = {
  Shadowsocks: 'ShadowSocks',
  ShadowsocksR: 'ShadowSocksR',
  VMess: 'Vmess',
  VLESS: 'Vless',
  Trojan: 'Trojan',
  SOCKS5: 'Socks5',
  HTTP: 'Http',
  Snell: 'Snell',
  AnyTLS: 'AnyTLS',
  Hysteria: 'Hysteria',
  Hysteria2: 'Hysteria2',
  TUIC: 'Tuic',
  WireGuard: 'WireGuard',
  SSH: 'Ssh',
  Sudoku: 'Sudoku',
  ShadowQUIC: 'ShadowQuic',
  Mieru: 'Mieru',
  'GOST Relay': 'GostRelay',
  MASQUE: 'Masque',
  TrustTunnel: 'TrustTunnel',
  EasyTier: 'EasyTier',
  OpenVPN: 'OpenVPN',
  Tailscale: 'Tailscale',
  ZeroTier: 'ZeroTier',
}
export const nativeFields = {
  BasicOption: '?tfo ?mptcp interface-name #routing-mark ip-version dialer-proxy',
  ShadowSocksOption:
    'name server #port password cipher ?udp plugin @plugin-opts ?udp-over-tcp #udp-over-tcp-version client-fingerprint',
  ShadowSocksROption: 'name server #port password cipher obfs obfs-param protocol protocol-param ?udp',
  VmessOption:
    'name server #port uuid #alterId cipher ?udp network ?tls @alpn ?skip-cert-verify name-cert-verify fingerprint certificate private-key servername ech-opts shadow-tls-opts restls-opts jls-opts reality-opts tlsmirror-opts mekya-opts:MekyaOptions mkcp-opts:MKCPOptions http-opts:HTTPOptions h2-opts:HTTP2Options grpc-opts:GrpcOptions ws-opts:WSOptions ?packet-addr ?xudp packet-encoding ?global-padding ?authenticated-length client-fingerprint',
  MKCPOptions:
    '#mtu #tti #uplink-capacity #downlink-capacity ?congestion #write-buffer #read-buffer seed header',
  MekyaOptions:
    'url #h2-pool-size #max-write-delay #max-request-size #polling-interval-initial #max-write-size #max-write-duration-ms #max-simultaneous-write-connection #packet-writing-buffer kcp:MKCPOptions',
  HTTPOptions: 'method @path @headers',
  HTTP2Options: '@host path',
  GrpcOptions:
    'grpc-service-name grpc-user-agent #ping-interval #max-connections #min-streams #max-streams',
  WSOptions:
    'path @headers #max-early-data early-data-header-name ?v2ray-http-upgrade ?v2ray-http-upgrade-fast-open',
  VlessOption:
    'name server #port uuid flow ?tls @alpn ?udp ?packet-addr ?xudp packet-encoding encryption network ech-opts shadow-tls-opts restls-opts jls-opts reality-opts http-opts:HTTPOptions h2-opts:HTTP2Options grpc-opts:GrpcOptions ws-opts:WSOptions xhttp-opts:XHTTPOptions @ws-headers ?skip-cert-verify name-cert-verify fingerprint certificate private-key servername client-fingerprint',
  XHTTPOptions:
    'path host mode @headers ?no-grpc-header x-padding-bytes ?x-padding-obfs-mode x-padding-key x-padding-header x-padding-placement x-padding-method uplink-http-method session-placement session-key session-table session-length seq-placement seq-key uplink-data-placement uplink-data-key uplink-chunk-size sc-max-each-post-bytes sc-min-posts-interval-ms #max-receive-buffer-per-stream reuse-settings:XHTTPReuseSettings download-settings:XHTTPDownloadSettings',
  XHTTPReuseSettings:
    'max-concurrency max-connections c-max-reuse-times h-max-request-times h-max-reusable-secs #h-keep-alive-period',
  XHTTPDownloadSettings:
    'path host @headers reuse-settings:XHTTPReuseSettings #max-receive-buffer-per-stream server #port ?tls @alpn ech-opts shadow-tls-opts restls-opts jls-opts reality-opts ?skip-cert-verify name-cert-verify fingerprint certificate private-key servername client-fingerprint',
  TrojanOption:
    'name server #port password @alpn sni ?skip-cert-verify name-cert-verify fingerprint certificate private-key ?udp network ech-opts shadow-tls-opts restls-opts jls-opts reality-opts grpc-opts:GrpcOptions ws-opts:WSOptions ss-opts:TrojanSSOption client-fingerprint',
  TrojanSSOption: '?enabled method password',
  Socks5Option:
    'name server #port username password ?tls ?udp ?skip-cert-verify name-cert-verify fingerprint certificate private-key',
  HttpOption:
    'name server #port username password ?tls sni ?skip-cert-verify name-cert-verify fingerprint certificate private-key @headers',
  SnellOption: 'name server #port psk userkey ?udp #version ?reuse mode @obfs-opts client-fingerprint',
  AnyTLSOption:
    'name server #port password @alpn sni ech-opts shadow-tls-opts restls-opts jls-opts client-fingerprint ?skip-cert-verify name-cert-verify fingerprint certificate private-key ?udp client-metadata #idle-session-check-interval #idle-session-timeout #min-idle-session ?disable-reuse',
  HysteriaOption:
    'name server #port ports protocol obfs-protocol up #up-speed down #down-speed auth auth-str obfs sni ech-opts ?skip-cert-verify name-cert-verify fingerprint certificate private-key @alpn #recv-window-conn #recv-window ?disable-mtu-discovery ?fast-open #hop-interval',
  Hysteria2Option:
    'name server #port ports hop-interval up down password obfs obfs-password #obfs-min-packet-size #obfs-max-packet-size sni ech-opts ?skip-cert-verify name-cert-verify fingerprint certificate private-key @alpn #cwnd bbr-profile #udp-mtu #handshake-timeout realm-opts:Hysteria2RealmOption #initial-stream-receive-window #max-stream-receive-window #initial-connection-receive-window #max-connection-receive-window',
  Hysteria2RealmOption:
    '?enable server-url token realm-id @stun-servers sni ?skip-cert-verify name-cert-verify fingerprint certificate private-key @alpn',
  TuicOption:
    'name server #port token uuid password ip #heartbeat-interval @alpn ?reduce-rtt #request-timeout udp-relay-mode congestion-controller ?disable-sni #max-udp-relay-packet-size ?fast-open #max-open-streams #cwnd bbr-profile ?skip-cert-verify name-cert-verify fingerprint certificate private-key #recv-window-conn #recv-window ?disable-mtu-discovery #max-datagram-frame-size sni ech-opts ?udp-over-stream #udp-over-stream-version',
  WireGuardOption:
    'name ip ipv6 private-key #workers #mtu ?udp #persistent-keepalive ip-stack:IPStackOption amnezia-wg-option:AmneziaWGOption @peers ?remote-dns-resolve @dns #refresh-server-ip-interval',
  WireGuardPeerOption: 'server #port public-key pre-shared-key @reserved @allowed-ips',
  AmneziaWGOption:
    '#version #jc #jmin #jmax #s1 #s2 #s3 #s4 h1 h2 h3 h4 i1 i2 i3 i4 i5 j1 j2 j3 #itime header-protection-key content-padding-addition rekey-after-time rekey-timeout reject-after-time keepalive-timeout max-handshake-attempts ?random-trailers ?disable-cookies',
  IPStackOption: 'mode congestion-controller',
  SshOption:
    'name server #port username password private-key private-key-passphrase @host-key @host-key-algorithms',
  SudokuOption:
    'name server #port key aead-method #padding-min #padding-max table-type ?enable-pure-downlink ?http-mask http-mask-mode ?http-mask-tls http-mask-host path-root multiplex http-mask-multiplex httpmask:SudokuHTTPMaskOptions custom-table @custom-tables',
  SudokuHTTPMaskOptions: '?disable mode ?tls host path-root multiplex',
  ShadowQuicOption:
    'name server #port username password sni @alpn @quic-versions ?udp-over-stream ?zero-rtt #keep-alive-interval congestion-controller up down #cwnd bbr-profile #recv-window-conn #recv-window ?disable-mtu-discovery #max-datagram-frame-size #max-open-streams',
  MieruOption:
    'name server #port port-range transport ?udp username password multiplexing handshake-mode traffic-pattern',
  GostRelayOption:
    'name server #port ?forward ?udp ?tls ?mux sni username password ?skip-cert-verify name-cert-verify fingerprint certificate private-key client-fingerprint',
  MasqueOption:
    'name server #port private-key public-key ip ipv6 uri sni #mtu ?udp #handshake-timeout ?skip-cert-verify name-cert-verify network congestion-controller #cwnd bbr-profile ip-stack:IPStackOption ?remote-dns-resolve @dns',
  TrustTunnelOption:
    'name server #port username password @alpn sni ech-opts client-fingerprint ?skip-cert-verify name-cert-verify fingerprint certificate private-key ?udp ?health-check ?quic congestion-controller #cwnd bbr-profile #max-connections #min-streams #max-streams',
  EasyTierOption:
    'name network-name network-secret hostname ipv4 ?dhcp @peers @listeners ?no-listener @mapped-listeners @exit-nodes @proxy-networks instance-name state-dir ?udp ?accept-dns ?enable-exit-node ?enable-encryption encryption-algorithm ?private-mode ?latency-first ?disable-p2p ?enable-kcp-proxy ?disable-kcp-input ?enable-quic-proxy ?disable-quic-input #mtu tld-dns-zone ?secure-mode local-private-key local-public-key',
  OpenVPNOption:
    'name server #port proto dev cipher @data-ciphers data-ciphers-fallback auth comp-lzo ca cert key tls-auth key-direction tls-crypt tls-crypt-v2 username password @peer-info #ping #ping-restart #tran-window #handshake-timeout #mtu ?udp ip-stack:IPStackOption ?remote-dns-resolve @dns',
  TailscaleOption:
    'name hostname auth-key control-url state-dir ?ephemeral ?udp ?accept-routes exit-node ?exit-node-allow-lan-access',
  ZeroTierOption:
    'name network state-dir identity-secret planet #mtu ip-stack:IPStackOption #physical-mtu ?udp ?remote-dns-resolve @dns ?low-bandwidth ?encrypted-hello #primary-port #secondary-port tcp-fallback-mode tcp-fallback-relay @orbit remote-trace-target #remote-trace-level',
  ZeroTierOrbitOption: 'world seed',
}
