% Made by r/tools/generate.py. Do not edit.
\name{isentropic_t_rise_compression}
\alias{isentropic_t_rise_compression}
\alias{isentropic_t_rise_compression_f32}
\title{isentropic t rise compression}
\description{Gives the rise of the gas temperature in a compressor with an isentropic efficiency.}
\usage{
isentropic_t_rise_compression(t1, p1, p2, k, eta)
isentropic_t_rise_compression_f32(t1, p1, p2, k, eta)
}
\arguments{
\item{t1}{The inlet temperature. (kelvin)}
\item{p1}{The inlet pressure. (pascal)}
\item{p2}{The outlet pressure. (pascal)}
\item{k}{The ratio of specific heats. (no unit)}
\item{eta}{The isentropic efficiency, above 0 and not above 1. (no unit)}
}
\value{One number: the temperature rise in kelvin.}
