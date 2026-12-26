% Made by r/tools/generate.py. Do not edit.
\name{nozzle_characteristic_velocity}
\alias{nozzle_characteristic_velocity}
\alias{nozzle_characteristic_velocity_f32}
\title{nozzle characteristic velocity}
\description{Gives the characteristic velocity c* of a chamber from its temperature and gas.}
\usage{
nozzle_characteristic_velocity(t0, k, r)
nozzle_characteristic_velocity_f32(t0, k, r)
}
\arguments{
\item{t0}{The chamber temperature. (kelvin)}
\item{k}{The ratio of specific heats. (no unit)}
\item{r}{The gas constant of the gas. (J/(kg K))}
}
\value{One number: c* in m/s.}
