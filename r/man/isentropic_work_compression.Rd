% Made by r/tools/generate.py. Do not edit.
\name{isentropic_work_compression}
\alias{isentropic_work_compression}
\alias{isentropic_work_compression_f32}
\title{isentropic work compression}
\description{Gives the work to compress a gas with an isentropic efficiency, for one mole.}
\usage{
isentropic_work_compression(t1, k, p1, p2, z, eta)
isentropic_work_compression_f32(t1, k, p1, p2, z, eta)
}
\arguments{
\item{t1}{The inlet temperature. (kelvin)}
\item{k}{The ratio of specific heats. (no unit)}
\item{p1}{The inlet pressure. (pascal)}
\item{p2}{The outlet pressure. (pascal)}
\item{z}{The compressibility factor. (no unit)}
\item{eta}{The isentropic efficiency, above 0 and not above 1. (no unit)}
}
\value{One number: the work in J/mol.}
