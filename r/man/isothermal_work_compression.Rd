% Made by r/tools/generate.py. Do not edit.
\name{isothermal_work_compression}
\alias{isothermal_work_compression}
\alias{isothermal_work_compression_f32}
\title{isothermal work compression}
\description{Gives the work to compress a gas at constant temperature, for one mole.}
\usage{
isothermal_work_compression(p1, p2, t, z)
isothermal_work_compression_f32(p1, p2, t, z)
}
\arguments{
\item{p1}{The inlet pressure. (pascal)}
\item{p2}{The outlet pressure. (pascal)}
\item{t}{The gas temperature. (kelvin)}
\item{z}{The compressibility factor. (no unit)}
}
\value{One number: the work in J/mol.}
