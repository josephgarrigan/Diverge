"""A network IP, or a block of them."""

from __future__ import annotations

from ipaddress import IPv4Address, IPv4Interface, IPv6Address, IPv6Interface
from typing import Annotated, Any, Literal

from pydantic import BeforeValidator, Field, TypeAdapter

from diverge_sdk._model import Model

__all__ = ["Ip", "IP", "IpVariant", "Cidr", "IpAddr", "IpNet", "canonical"]

IpAddr = IPv4Address | IPv6Address
"""One IP, v4 or v6: Rust's `IpAddr`, written as its text."""


def _block(value: Any) -> Any:
    """A block is written with its prefix length, as `ipnet` reads one: a
    string with no `/` is no block."""
    if isinstance(value, str) and "/" not in value:
        raise ValueError("a block is an IP and a prefix length, as `10.0.0.0/24`")
    return value


IpNet = Annotated[IPv4Interface | IPv6Interface, BeforeValidator(_block)]
"""A block of IPs, as `10.0.0.0/24` or `2001:db8::/32`: Rust's
`ipnet::IpNet`, which keeps the address it was written with (so
`10.0.0.7/24` is written back so) and contains every IP of its
network."""


def canonical(ip: IpAddr) -> IpAddr:
    """`ip`, an IPv4 address mapped into IPv6 read as the IPv4 address it
    maps: Rust's `IpAddr::to_canonical`."""
    if isinstance(ip, IPv6Address) and ip.ipv4_mapped is not None:
        return ip.ipv4_mapped
    return ip


class IpVariant(Model):
    """Exactly this IP: the variant `Ip::Ip`."""

    type: Literal["ip"] = "ip"
    ip: IpAddr
    """The IP, v4 or v6."""

    def contains(self, ip: IpAddr) -> bool:
        """Whether `ip` is this IP, each read canonically."""
        return canonical(self.ip) == canonical(ip)


class Cidr(Model):
    """Every IP in this block."""

    type: Literal["cidr"] = "cidr"
    cidr: IpNet
    """The block, as `10.0.0.0/24` or `2001:db8::/32`."""

    def contains(self, ip: IpAddr) -> bool:
        """Whether `ip`, read canonically, is in this block's network."""
        ip = canonical(ip)
        network = self.cidr.network
        return ip.version == network.version and ip in network

    def trunc(self) -> Cidr:
        """The same block with its host bits cleared, `10.0.0.7/24` as
        `10.0.0.0/24`: `ipnet`'s `trunc`."""
        network = self.cidr.network
        block = IPv4Interface(network) if isinstance(network.network_address, IPv4Address) else IPv6Interface(network)
        return Cidr(cidr=block)


Ip = Annotated[IpVariant | Cidr, Field(discriminator="type")]
"""A network IP, or a block of them: what an incoming provider may dial
from. Tagged by
`type`: `{"type":"ip","ip":"10.0.0.7"}`, `{"type":"cidr","cidr":"10.0.0.0/24"}`.
An IP is never a dial target: that is an address, a `host:port` or a
URL. Each variant's `contains` says whether an IP is it, or in it; an
IPv4 address mapped into IPv6 is read as the IPv4 address it maps."""

IP: TypeAdapter[IpVariant | Cidr] = TypeAdapter(Ip)
