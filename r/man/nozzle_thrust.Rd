% Made by r/tools/generate.py. Do not edit.
\name{nozzle_thrust}
\alias{nozzle_thrust}
\alias{nozzle_thrust_f32}
\title{nozzle thrust}
\description{Gives the thrust from the throat area, the chamber pressure and the thrust coefficient.}
\usage{
nozzle_thrust(throat_area, p0, coefficient)
nozzle_thrust_f32(throat_area, p0, coefficient)
}
\arguments{
\item{throat_area}{The throat area. (square metre)}
\item{p0}{The chamber pressure. (pascal)}
\item{coefficient}{The thrust coefficient. (no unit)}
}
\value{One number: the thrust in newtons.}
