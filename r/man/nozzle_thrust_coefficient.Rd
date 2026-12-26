% Made by r/tools/generate.py. Do not edit.
\name{nozzle_thrust_coefficient}
\alias{nozzle_thrust_coefficient}
\alias{nozzle_thrust_coefficient_f32}
\title{nozzle thrust coefficient}
\description{Gives the thrust coefficient of a nozzle from its area ratio and the ambient pressure ratio.}
\usage{
nozzle_thrust_coefficient(area_ratio, ambient_pressure_ratio, k)
nozzle_thrust_coefficient_f32(area_ratio, ambient_pressure_ratio, k)
}
\arguments{
\item{area_ratio}{The exit area over the throat area. (no unit)}
\item{ambient_pressure_ratio}{The ambient pressure over the chamber pressure. (no unit)}
\item{k}{The ratio of specific heats. (no unit)}
}
\value{One number: the thrust coefficient (no unit).}
